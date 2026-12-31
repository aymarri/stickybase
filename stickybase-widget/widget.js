// Stickybase: 1 note from the copy that Stickybase keeps in Google Drive, with Done on each open item.
// Done, Add and Delete each make 1 new small file, which Stickybase picks up. Nothing else in Drive changes.
const COPY = "stickybase-notes.txt", TICK = "stickybase-tick-", ADD = "stickybase-add-", DELETE = "stickybase-delete-", KEEP = 39, ROOM = 40000, HOUR = 3600000, OLD = 3 * HOUR, WAIT = 600000, OPEN = 180000, LONGEST = 60;
const FULL = { maxWidth: "infinity", maxHeight: "infinity" }, LEFT = { maxWidth: "infinity", frameAlign: "leading" }, P = { privacy: true };
const settingsOf = ctx => ctx.settings ?? Object.fromEntries(Object.entries(widget.settings).map(([key, s]) => [key, s.default]));
const count = (n, one, many = one + "s") => n + " " + (+n === 1 ? one : many);
const str = v => (typeof v === "string" ? v.replace(/\s+/g, " ").trim() : "");

const DAY = 86400000;
const dayAt = (year, month, day) => Date.UTC(year, month - 1, day) / DAY;
const FORMATS = new Map(), formatOf = (locale, options) => { const key = locale + JSON.stringify(options); if (!FORMATS.has(key)) FORMATS.set(key, new Intl.DateTimeFormat(locale, options)); return FORMATS.get(key); };
const dayOf = (when, zone) => {
  if (typeof when === "string" && /^\d{4}-\d{2}-\d{2}([T ][\d:.]+)?$/.test(when)) return dayAt(+when.slice(0, 4), +when.slice(5, 7), +when.slice(8, 10));
  if (typeof when === "number" && Math.abs(when) < 1e7) return when;
  const date = new Date(typeof when === "number" && when >= 1e9 && when < 4e9 ? when * 1000 : when ?? NaN), p = {};
  if (isNaN(date)) return NaN;
  for (const { type, value } of formatOf("en-US", { timeZone: zone, year: "numeric", month: "numeric", day: "numeric" }).formatToParts(date)) p[type] = +value;
  return dayAt(p.year, p.month, p.day);
};
const sayDay = (day, locale, options = { weekday: "short", month: "short", day: "numeric" }) => formatOf(locale, { ...options, timeZone: "UTC" }).format(new Date(day * DAY));

// COLORS. The ground is the note's own color, in dark mode a deep twin of it. The ink is the side that reads best.
const rgb = c => [1, 3, 5].map(i => parseInt(c.slice(i, i + 2), 16)), hex = v => "#" + v.map(x => Math.round(x).toString(16).padStart(2, "0")).join("").toUpperCase();
const mix = (a, b, part) => { const x = rgb(a), y = rgb(b); return hex(x.map((v, i) => v + (y[i] - v) * part)); };
const light = c => { const [r, g, b] = rgb(c).map(v => (v /= 255) <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const contrast = (a, b) => { const x = light(a), y = light(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
const until = (from, to, test) => { for (let i = 0; i < 20; i++) { const c = mix(from, to, i / 20); if (test(c)) return c; } return to; };
const sheet = (color, least = 8) => {
  const dark = contrast(color, "#000000") < contrast(color, "#FFFFFF"), ink = mix(color, dark ? "#FFFFFF" : "#000000", dark ? 0.92 : 0.86);
  const ground = until(color, dark ? "#000000" : "#FFFFFF", c => contrast(c, ink) >= least), soft = part => until(mix(ink, ground, part), ink, c => contrast(c, ground) >= 4.6);
  return { ground, ink, gray: soft(0.3), muted: soft(0.42), line: mix(ground, ink, 0.2), key: mix(ground, ink, 0.16), red: until(dark ? "#FF9C8A" : "#B3190E", ink, c => contrast(c, ground) >= 4.6) };
};
// The palette can give a note a color of its own here. The first 8 are those of Stickybase. Nothing of it goes to the laptop.
const COLORS = { Yellow: "#FFE27A", Peach: "#FFC6A0", Pink: "#F9B7CF", Lilac: "#D3C1F5", Blue: "#A9D5F7", Mint: "#B5E3BD", Paper: "#F7F3E8", Slate: "#2E3440", Red: "#7A1F24", Green: "#1F5136", Teal: "#164E55", Navy: "#1D2B53", Purple: "#46306E", Black: "#141416" };
// VoiceOver needs each label whole.
const CHOSEN = { Yellow: "Yellow, chosen", Peach: "Peach, chosen", Pink: "Pink, chosen", Lilac: "Lilac, chosen", Blue: "Blue, chosen", Mint: "Mint, chosen", Paper: "Paper, chosen", Slate: "Slate, chosen", Red: "Red, chosen", Green: "Green, chosen", Teal: "Teal, chosen", Navy: "Navy, chosen", Purple: "Purple, chosen", Black: "Black, chosen" }, PLAIN = { Yellow: "Yellow", Peach: "Peach", Pink: "Pink", Lilac: "Lilac", Blue: "Blue", Mint: "Mint", Paper: "Paper", Slate: "Slate", Red: "Red", Green: "Green", Teal: "Teal", Navy: "Navy", Purple: "Purple", Black: "Black" };
// MIXING. A color of one's own is [hue, strength, brightness]. A tap on a row changes that part alone.
const HUES = [[0, "Red", "Red, chosen"], [14, "Coral", "Coral, chosen"], [28, "Orange", "Orange, chosen"], [42, "Amber", "Amber, chosen"], [54, "Yellow", "Yellow, chosen"], [82, "Lime", "Lime, chosen"], [130, "Green", "Green, chosen"], [160, "Jade", "Jade, chosen"], [180, "Teal", "Teal, chosen"], [200, "Sky", "Sky, chosen"], [220, "Blue", "Blue, chosen"], [255, "Violet", "Violet, chosen"], [285, "Purple", "Purple, chosen"], [330, "Pink", "Pink, chosen"]];
const STRENGTHS = [[0, "Strength 1", "Strength 1, chosen"], [15, "Strength 2", "Strength 2, chosen"], [30, "Strength 3", "Strength 3, chosen"], [45, "Strength 4", "Strength 4, chosen"], [60, "Strength 5", "Strength 5, chosen"], [80, "Strength 6", "Strength 6, chosen"], [100, "Strength 7", "Strength 7, chosen"]];
const BRIGHTS = [[12, "Brightness 1", "Brightness 1, chosen"], [22, "Brightness 2", "Brightness 2, chosen"], [34, "Brightness 3", "Brightness 3, chosen"], [48, "Brightness 4", "Brightness 4, chosen"], [62, "Brightness 5", "Brightness 5, chosen"], [76, "Brightness 6", "Brightness 6, chosen"], [88, "Brightness 7", "Brightness 7, chosen"]];
const isMix = v => Array.isArray(v) && v.length === 3 && v.every(Number.isFinite);
const hexOf = ([h, s, l]) => { const a = s / 100 * Math.min(l / 100, 1 - l / 100); return hex([0, 8, 4].map(n => { const k = (n + h / 30) % 12; return 255 * (l / 100 - a * Math.max(-1, Math.min(k - 3, 9 - k, 1))); })); };
const nearest = (list, v, gap = (a, b) => Math.abs(a - b)) => list.reduce((best, x) => (gap(x[0], v) < gap(best[0], v) ? x : best))[0];
// Where mixing starts: near the color that the note has now.
const mixOf = c => {
  const [r, g, b] = rgb(c).map(v => v / 255), top = Math.max(r, g, b), low = Math.min(r, g, b), d = top - low, l = (top + low) / 2;
  const h = !d ? 220 : 60 * (top === r ? ((g - b) / d + 6) % 6 : top === g ? (b - r) / d + 2 : (r - g) / d + 4);
  return [nearest(HUES, h, (a, b) => Math.min(Math.abs(a - b), 360 - Math.abs(a - b))), nearest(STRENGTHS, d ? 100 * d / (1 - Math.abs(2 * l - 1)) : 0), nearest(BRIGHTS, l * 100)];
};
const mixed = m => sheet(hexOf(m), 5.5);
const colorsOf = (colour, chosen) => {
  // A color that the person chose here stays the same in dark mode.
  const picked = isMix(chosen) ? mixed(chosen) : COLORS[chosen] && sheet(COLORS[chosen]);
  if (picked) return Object.fromEntries(Object.entries(picked).map(([k, v]) => [k, { light: v, dark: v }]));
  const own = /^#[0-9a-f]{6}$/i.test(colour) ? colour : "#FFE27A", day = sheet(own), night = sheet(until(own, "#121216", c => light(c) < 0.045));
  return Object.fromEntries(Object.keys(day).map(k => [k, { light: day[k], dark: night[k] }]));
};

// THE COPY. Drive hands a text file over as Markdown, with a \ before each mark. That goes before the JSON is read.
const readCopy = text => {
  let d; try { d = JSON.parse(text); } catch { d = JSON.parse(text.replace(/\\([^A-Za-z0-9\s])/g, "$1")); }
  if (d?.version !== 1 || !Array.isArray(d.notes)) throw new Error("The copy has another shape");
  return d;
};
const isTick = x => x.kind === "tick", same = (a, b) => a.note === b.note && a.text === b.text;
const bytes = v => { let n = 0; for (const c of JSON.stringify(v)) n += c < "\u0080" ? 1 : c < "\u0800" ? 2 : c.length > 1 ? 4 : 3; return n; };
const notesOf = d => {
  const all = d.notes.filter(n => n && Number.isInteger(n.id)).slice(0, 60).map(n => {
    const items = (Array.isArray(n.items) ? n.items : []).filter(x => x && Number.isInteger(x.index) && str(x.text))
      .map(x => ({ index: x.index, kind: x.kind === "text" ? "text" : "tick", text: x.text, done: x.done === true, due: str(x.due) }));
    return { id: n.id, title: str(n.title), sub: str(n.subheading), colour: str(n.colour), items, more: Number(n.leftOut) || 0, full: n.full === true };
  });
  // Open items first. What does not fit is counted.
  for (const n of all) n.items = [...n.items.filter(x => !x.done), ...n.items.filter(x => x.done)];
  let room = ROOM - all.length * 900;
  const kept = all.map(() => []);
  for (let i = 0; i < KEEP; i++) all.forEach((n, k) => { const x = n.items[i], size = x && bytes(x); if (x && size <= Math.min(room, 6000)) { kept[k].push(x); room -= size; } });
  return all.map((n, k) => ({ ...n, items: kept[k], more: n.more + n.items.length - kept[k].length }));
};

// TICKS made here stay ticked until a newer copy has them, the item is gone, or a much newer copy still shows it open (then it was unticked on the laptop).
const stillWaits = (notes, copied) => k => {
  const twins = notes.find(n => n.id === k.note)?.items.filter(x => isTick(x) && x.text === k.text) ?? [];
  return twins.some(x => !x.done) && twins.filter(x => x.done).length <= k.had && copied * 1000 <= k.at + WAIT;
};
// Which items are ticked now: by place, else the first open one with the same text.
const tickedOf = (s, note) => {
  const hit = new Set(note.items.filter(x => x.done));
  for (const k of s.ticks.filter(k => k.note === note.id)) {
    const open = note.items.filter(x => isTick(x) && x.text === k.text && !hit.has(x)), x = open.find(x => x.index === k.index) ?? open[0];
    if (x) hit.add(x);
  }
  return hit;
};
// ADDED AND DELETED here: shown at once, until a copy says that this very one is settled. Each has a number of its own, so that Stickybase does it once.
const asksOf = (s, note, kind) => (s.asks ?? []).filter(k => k.note === note.id && k.kind === kind);
const numberOf = ctx => ctx.now + "-" + Math.floor(Math.random() * 1000000);
const shownOf = (s, note) => {
  const gone = new Set();
  for (const k of asksOf(s, note, "delete")) {
    const twins = note.items.filter(x => x.text === k.text && !gone.has(x)), at = twins.find(x => x.index === k.index), like = twins.filter(x => x.done === k.done);
    // In a newer copy a ticked item can have another place, and its twin the old one.
    const x = k.copied === s.copied ? at : like.find(x => x.index === k.index) ?? like[0] ?? at ?? twins[0];
    if (x) gone.add(x);
  }
  const left = note.items.filter(x => !gone.has(x)), fresh = asksOf(s, note, "add").map(k => ({ index: "new" + k.id, kind: "tick", text: k.text, done: false, due: "", fresh: true }));
  return { ...note, items: [...left.filter(x => !x.done), ...fresh, ...left.filter(x => x.done)] };
};
// THE KEYBOARD. iOS opens none in a widget, so each key is a button.
const LETTERS = ["ABCDEFG", "HIJKLMN", "OPQRSTU", "VWXYZ"], MARKS = ["1234567", "890.,-'", "!?&+/()", ":%\u20ac\u00a3#"];
const neat = v => { const w = v.replace(/\s+/g, " ").trim(); return w.charAt(0).toUpperCase() + w.slice(1); };
const write = (ctx, change) => { const s = ctx.state; s.draft = change(s.draft ?? "").slice(0, LONGEST); if (s.typing) s.typing = { ...s.typing, sent: false, until: ctx.now + OPEN }; };

const nameOf = n => n.title || n.sub || "Note";
// Edit Widget can name a note: by its title, its subheading, its first item, or its number in the list.
const noteOf = ctx => {
  const { notes, pick } = ctx.state, q = str(settingsOf(ctx).title).toLowerCase(), low = x => str(x).toLowerCase();
  if (!q) return notes.find(n => n.id === pick) ?? notes[0];
  return notes.find(n => low(n.title) === q) ?? notes.find(n => low(n.sub) === q) ?? notes.find(n => low(n.title).startsWith(q)) ?? notes.find(n => low(n.items[0]?.text).startsWith(q)) ?? (/^\d+$/.test(q) ? notes[q - 1] : undefined);
};
// The palette, the keyboard and deleting: 1 of them at a time, open in this size alone, and each closes by itself.
const isOpen = (ctx, mode) => { const p = ctx.state[mode]; return !!p && p.family === ctx.family && p.until > ctx.now && p.note === noteOf(ctx)?.id; };
const turn = (ctx, mode, more) => {
  const s = ctx.state, note = noteOf(ctx), open = note && !isOpen(ctx, mode);
  // Deleting leaves the palette open, so that its button stays under the finger.
  if (mode !== "wiping") s.picking = s.typing = null;
  s.wiping = s.armed = null;
  if (open) s[mode] = { note: note.id, family: ctx.family, until: ctx.now + OPEN, ...more };
};
// Makes 1 new file beside the copy. False when iOS wants a second tap, which must send the very same.
const leave = async (ctx, armed, title, body) => {
  const s = ctx.state;
  if (!s.folder) throw new Error("The folder of the copy is not known");
  try {
    await connector.call("create_file", { title: title + ".txt", parentId: s.folder, contentMimeType: "text/plain", disableConversionToGoogleType: true, textContent: JSON.stringify(body) });
  } catch (e) { if (!e.confirm) throw e; s.armed = { ...armed, until: ctx.now + 20000 }; return false; }
  s.armed = null;
  return true;
};
const armedFor = (ctx, act, note, index) => { const a = ctx.state.armed; return a && (a.act ?? "done") === act && a.note === note && a.index === index && a.until > ctx.now ? a : null; };
// About how wide a text is at font 15, a little too wide rather than too narrow.
const wide15 = v => [...v].reduce((w, k) => w + 15 * (/[ iljtfrI.,:;'!|()-]/.test(k) ? 0.35 : /[mwMW@%]/.test(k) ? 0.95 : /[A-Z0-9]/.test(k) ? 0.7 : k.codePointAt(0) > 0x2e7f ? 1.3 : 0.58), 0);
const keepColour = (ctx, note, colour) => {
  const s = ctx.state, colours = { ...s.colours };
  delete colours[note]; if (colour) colours[note] = colour;
  s.colours = Object.fromEntries(Object.entries(colours).slice(-100)); if (s.picking) s.picking = { ...s.picking, until: ctx.now + OPEN };
};
const lookOf = ctx => {
  const s = ctx.state, raw = noteOf(ctx), note = raw && shownOf(s, raw), hit = raw ? tickedOf(s, { ...raw, items: note.items.filter(x => !x.fresh) }) : new Set(), ticks = note ? note.items.filter(isTick) : [];
  return { note, hit, total: ticks.length, open: ticks.filter(x => !hit.has(x)) };
};

widget = {
  layout: 2,
  settings: { title: { title: "Title", type: "text", default: "" } },
  initialState: { notes: [], pick: 0, ticks: [], folder: "", copied: 0, missing: false, at: 0, armed: null, colours: {}, picking: null, asks: [], can: false, typing: null, draft: "", wiping: null },
  refreshMinutes: 15,
  leftOut: { small: ["refresh", "palette", "paint", "custom", "blend", "keyboard", "type", "space", "erase", "marks", "add", "deleting", "remove"], medium: ["custom", "blend", "keyboard", "type", "space", "erase", "marks", "add", "deleting", "remove"] },
  async load(ctx) {
    const s = ctx.state;
    const { data: found } = await connector.call("search_files", { query: "title = '" + COPY + "' and owner = 'me'", orderBy: "modifiedTime desc", pageSize: 5, excludeContentSnippets: true });
    if (!found || typeof found !== "object" || (found.files !== undefined && !Array.isArray(found.files))) throw new Error("search_files gave another shape");
    const file = (found.files ?? []).find(x => x && x.id && x.title === COPY && !x.trashed);
    if (!file) { s.missing = true; s.notes = []; s.ticks = []; s.asks = []; s.at = ctx.now; return; }
    const { data: read } = await connector.call("read_file_content", { fileId: file.id });
    // Drive gives an empty text for a file that is seconds old. The last notes then stay.
    if (typeof read?.fileContent !== "string" || !read.fileContent.trim()) throw new Error("Drive has not read the copy yet");
    const copy = readCopy(read.fileContent), notes = notesOf(copy), copied = Number(copy.copied) || 0;
    s.ticks = s.ticks.filter(stillWaits(notes, copied));
    // Only a Stickybase that can add and delete says what is settled. After a day without an answer, the copy is right.
    const settled = new Set(Array.isArray(copy.settled) ? copy.settled : []);
    s.can = Array.isArray(copy.settled);
    s.asks = (s.asks ?? []).filter(k => !settled.has(k.id) && copied * 1000 <= k.at + DAY && notes.some(n => n.id === k.note));
    for (const n of notes) { const hit = tickedOf(s, n); n.items = [...n.items.filter(x => !hit.has(x)), ...n.items.filter(x => hit.has(x))]; }
    s.notes = notes; s.copied = copied; s.folder = file.parentId ?? ""; s.missing = false; s.at = ctx.now;
  },
  timeline(ctx) {
    const s = ctx.state, midnight = new Date(ctx.now).setHours(24, 0, 1);
    const later = (x, at) => (x?.until > at ? x : null);
    return [s.armed?.until, s.picking?.until, s.typing?.until, s.wiping?.until, midnight].filter(x => x > ctx.now).sort((a, b) => a - b)
      .map(at => ({ at, state: { armed: later(s.armed, at), picking: later(s.picking, at), typing: later(s.typing, at), wiping: later(s.wiping, at) } }));
  },
  actions: {
    async refresh(ctx) { await widget.load(ctx); },
    next(ctx) { const { notes } = ctx.state, i = notes.indexOf(noteOf(ctx)); if (notes.length) ctx.state.pick = notes[(i + 1) % notes.length].id; },
    palette(ctx) { turn(ctx, "picking", { mix: isMix(ctx.state.colours?.[noteOf(ctx)?.id]) }); },
    keyboard(ctx) { turn(ctx, "typing"); },
    deleting(ctx) { turn(ctx, "wiping"); },
    type(ctx, a) { write(ctx, v => v + a.key); },
    space(ctx) { write(ctx, v => (v && !v.endsWith(" ") ? v + " " : v)); },
    erase(ctx) { write(ctx, v => v.slice(0, -1)); },
    marks(ctx) { const s = ctx.state; if (s.typing) s.typing = { ...s.typing, marks: !s.typing.marks, until: ctx.now + OPEN }; },
    async add(ctx, a) {
      const s = ctx.state, note = s.notes.find(n => n.id === a.note), text = neat(s.draft ?? "");
      if (!text || !note || note.full || !s.can) return;
      const before = armedFor(ctx, "add", note.id, text), id = before?.id ?? numberOf(ctx);
      if (!await leave(ctx, { act: "add", note: note.id, index: text, id }, ADD + note.id + "-" + id, { id, note: note.id, text })) return;
      s.asks = [...(s.asks ?? []), { kind: "add", id, note: note.id, text, at: ctx.now }].slice(-40); s.draft = "";
      if (s.typing) s.typing = { ...s.typing, sent: true, until: ctx.now + OPEN };
    },
    // The first tap only asks. The second one deletes.
    async remove(ctx, a) {
      const s = ctx.state, note = s.notes.find(n => n.id === a.note), shown = note && shownOf(s, note), x = shown?.items.find(x => x.index === a.index && x.text === a.text);
      if (!x || x.fresh || !s.can) return;
      if (s.wiping) s.wiping = { ...s.wiping, until: ctx.now + OPEN };
      const before = armedFor(ctx, "delete", note.id, x.index);
      if (!before) { s.armed = { act: "delete", note: note.id, index: x.index, sure: true, until: ctx.now + 10000 }; return; }
      const id = before.id ?? numberOf(ctx), done = tickedOf(s, { ...note, items: shown.items.filter(y => !y.fresh) }).has(x);
      if (!await leave(ctx, { act: "delete", note: note.id, index: x.index, id }, DELETE + note.id + "-" + id, { id, note: note.id, index: x.index, text: x.text, done })) return;
      s.asks = [...(s.asks ?? []), { kind: "delete", id, note: note.id, index: x.index, text: x.text, done, copied: s.copied, at: ctx.now }].slice(-40);
      // Its tick goes too, or a twin would look ticked.
      const mine = k => k.note === note.id && k.text === x.text, tick = x.done ? null : s.ticks.find(k => mine(k) && k.index === x.index) ?? (done ? s.ticks.find(mine) : null);
      if (tick) s.ticks = s.ticks.filter(k => k !== tick);
    },
    // From the ready colors to the rows for mixing, and back.
    custom(ctx) { const s = ctx.state; if (s.picking) s.picking = { ...s.picking, mix: !s.picking.mix, until: ctx.now + OPEN }; },
    blend(ctx, a) { if (isMix(a.colour)) keepColour(ctx, a.note, a.colour); },
    paint(ctx, a) { keepColour(ctx, a.note, COLORS[a.colour] ? a.colour : null); },
    async done(ctx, a) {
      const s = ctx.state, note = s.notes.find(n => n.id === a.note), x = note?.items.find(x => x.index === a.index && x.text === a.text);
      if (!x || !isTick(x) || tickedOf(s, note).has(x)) return;
      // The second tap must send the very same input, so the time of the first tap is kept.
      const at = armedFor(ctx, "done", note.id, x.index)?.at ?? ctx.now;
      if (!await leave(ctx, { act: "done", note: note.id, index: x.index, at }, TICK + note.id + "-" + x.index + "-" + at, { note: note.id, index: x.index, text: x.text })) return;
      const tick = { note: note.id, index: x.index, text: x.text, at };
      tick.had = note.items.filter(y => y.done && y.text === x.text).length + s.ticks.filter(k => same(k, tick)).length;
      s.ticks = [...s.ticks, tick].slice(-60);
    },
  },
  render(ctx) {
    const f = ctx.family, s = ctx.state, small = f === "small", medium = f === "medium", wide = f === "extraWide", xl = f === "extraLarge", big = !small && !medium;
    const { note, hit, open, total } = lookOf(ctx), own = s.colours?.[note?.id], c = colorsOf(note?.colour, own), picking = isOpen(ctx, "picking"), typing = big && isOpen(ctx, "typing"), wiping = big && isOpen(ctx, "wiping"), mixing = picking && !!s.picking.mix && f !== "medium", today = dayOf(ctx.now, ctx.timeZone), fixed = !!str(settingsOf(ctx).title);
    const root = { containerBackground: { linear: [c.ground, c.ground] }, tint: c.ink, color: c.ink, design: "rounded", padding: 4, ...FULL };
    const t = (v, font, weight, o = {}) => Text(String(v), { font, weight, color: c.ink, lineLimit: 1, ...o }), quiet = (v, font = 15, o = {}) => t(v, font, "regular", { color: c.gray, ...o });
    const round = (icon, label, action, o) => Button({ action }, Icon(icon, { label, font: 17, color: c.gray, width: 32, height: 32, ...o }));
    // With more than 1 note, its name goes on to the next one.
    const name = (v, font, o, whole) => { const more = !fixed && s.notes.length > 1, words = t(more && !small ? v + " ›" : v, font, "bold", { ...P, accentable: true, minScale: small ? 1 : 0.8, height: 32, ...LEFT, ...o }), slot = whole ? LEFT : small ? { width: 68 } : medium ? { width: 108 } : LEFT;
      return more ? HStack({ spacing: 0, ...LEFT }, Button({ action: "next", ...slot }, words), Spacer({ minLength: 0 })) : words; };
    const plus = o => (big && s.can && note ? round("plus", "Add", "keyboard", o) : null);
    if (!note || (!note.items.length && !typing)) {
      const [head, line, icon] = note ? [note.more ? "Too long" : "Empty note", nameOf(note), "note"] : s.missing ? ["No notes yet", "Google Drive", "note"] : s.notes.length ? ["Not found", str(settingsOf(ctx).title), "note"]
        : ctx.loadError ? ["No notes now", "Not loaded", "cloud-slash"] : !s.at ? ["Opening", "Your note", "note"] : ["None picked", "Phone notes", "note"];
      return VStack({ ...root, align: "leading", spacing: 4 },
        HStack({ align: "top", spacing: 8, maxWidth: "infinity" }, Icon(icon, { font: 28, style: "duotone", color: c.ink, fill: c.key }), Spacer(), plus(), small ? null : round("arrow-clockwise", "Refresh", "refresh", { frameAlign: "topTrailing" })),
        Spacer(), quiet(line, 15, note || s.notes.length ? P : {}), s.notes.length > 1 && note ? name(head, small ? 17 : 28, {}, true) : t(head, small ? 17 : 28, "bold", { accentable: true }));
    }
    const size = small ? 15 : 13;
    const when = x => { const n = dayOf(x.due, ctx.timeZone) - today; return isNaN(n) ? null : { late: n < 0, words: n < 0 ? count(-n, "day") + " late" : !n ? "Today" : n === 1 ? "Tomorrow" : sayDay(today + n, ctx.locale) }; };
    const key = (x, o) => {
      const on = !!armedFor(ctx, "done", note.id, x.index);
      return Button({ action: "done", args: { note: note.id, index: x.index, text: x.text } }, t(on ? "Tap again" : "Done", size, "semibold", { color: on ? c.ground : c.ink, background: on ? c.ink : c.key, clip: "capsule", width: 88, height: 32, ...o }));
    };
    const bin = x => { const on = armedFor(ctx, "delete", note.id, x.index);
      return Button({ action: "remove", args: { note: note.id, index: x.index, text: x.text } }, t(on ? (on.sure ? "Sure?" : "Tap again") : "Delete", size, "semibold", { color: on ? c.ground : c.ink, background: on ? c.red : c.key, clip: "capsule", width: 88, height: 32 })); };
    const sent = o => quiet("Sent", size, { width: 88, height: 32, ...o });
    const ticked = o => HStack({ spacing: 6, width: 88, height: 32, ...o }, Icon("check", { font: 17, weight: "semibold", color: c.gray }), quiet("Done", size));
    const words = (x, lines) => { const gone = hit.has(x), due = !gone && when(x);
      return VStack({ align: "leading", spacing: medium ? 0 : 4, ...LEFT }, t(str(x.text), size, gone || !isTick(x) ? "regular" : "semibold", { ...P, color: gone ? c.muted : c.ink, lineLimit: due || small ? lines : 3, textAlign: "leading", ...LEFT }),
        due ? quiet(due.words, 13, { ...P, color: due.late ? c.red : c.gray, weight: due.late ? "semibold" : "regular", ...LEFT }) : null); };
    const age = ctx.now - s.copied * 1000, span = age < 48 * HOUR ? count(Math.floor(age / HOUR), "hour") : count(Math.floor(age / DAY), "day"), old = s.copied && age > OLD;
    const left = !total ? "No tasks" : open.length ? open.length + " left" : "All done";
    const room = ctx.height - 68 - (xl ? (mixing ? 250 : picking ? 144 : 174) : f === "large" ? (mixing ? 226 : picking ? 116 : 32) : wide ? 6 : 0), n = small ? 1 : medium ? 2 : f === "large" ? (mixing ? 1 : picking ? 3 : 4) : xl && mixing ? 4 : 5, h = Math.floor(room / n) - (small ? 0 : 1);
    const ruled = (id, part) => VStack({ spacing: 0, maxWidth: "infinity" }, part, Rectangle({ fill: c.line, height: 1, maxWidth: "infinity" }));
    const row = x => small
      ? VStack({ align: "leading", spacing: 0, height: h, ...LEFT }, words(x, isTick(x) ? 2 : 4), Spacer({ minLength: 0 }), !isTick(x) ? null : x.fresh ? sent({ width: undefined, ...LEFT }) : hit.has(x) ? ticked({ width: undefined, ...LEFT }) : key(x, { width: undefined, maxWidth: "infinity" }))
      : ruled(x.index, HStack({ spacing: 8, height: h, ...LEFT }, words(x, 2), x.fresh ? sent() : wiping ? bin(x) : !isTick(x) ? null : hit.has(x) ? ticked() : key(x)));
    const last = [note.more && note.more + " more on the laptop", old && "Copied " + span + " ago"].filter(Boolean);
    const foot = last.length ? VStack({ align: "leading", spacing: 2, height: h, ...LEFT }, last.map(v => quiet(v, 13, { ...LEFT, lineLimit: small ? 2 : 1, textAlign: "leading" }))) : null;
    const refresh = o => round("arrow-clockwise", "Refresh", "refresh", o);
    const palette = o => round("palette", "Colours", "palette", o);
    const swatch = (action, colour, label, look, on, row = 0) => Button({ action, args: { note: note.id, colour, row }, label }, ZStack({ width: 32, height: 32 }, Circle({ fill: look.ground, width: 30, height: 30 }), Circle({ stroke: c.gray, lineWidth: 1.5, width: 30, height: 30 }), on ? Icon("check", { font: 17, weight: "bold", color: look.ink }) : null));
    const line7 = part => HStack({ spacing: 0, maxWidth: "infinity" }, part.flatMap((x, i) => [i ? Spacer({ minLength: 8 }) : null, x]));
    const ready = Object.keys(COLORS).map(k => swatch("paint", k, own === k ? CHOSEN[k] : PLAIN[k], sheet(COLORS[k]), own === k));
    const now = isMix(own) ? own : mixOf(COLORS[own] ?? (/^#[0-9a-f]{6}$/i.test(note.colour) ? note.colour : "#FFE27A"));
    // The hues stay easy to tell apart, also for a gray, a very dark or a very pale color.
    const part = (list, at) => list.map(([v, plain, chosen]) => { const m = now.map((x, i) => (i === at ? v : x)), on = isMix(own) && own[at] === v; if (!at && !m[1]) m[1] = 60;
      return swatch("blend", m, on ? chosen : plain, mixed(at ? m : [v, Math.max(m[1], 60), Math.min(Math.max(m[2], 34), 76)]), on, at); });
    const colours = !mixing ? VStack({ spacing: 12, maxWidth: "infinity" }, line7(ready.slice(0, 7)), line7(ready.slice(7))) : VStack({ spacing: 8, align: "leading", ...LEFT },
      line7(part(HUES, 0).slice(0, 7)), line7(part(HUES, 0).slice(7)), VStack({ spacing: 2, align: "leading", ...LEFT }, quiet("Strength", 13), line7(part(STRENGTHS, 1))), VStack({ spacing: 2, align: "leading", ...LEFT }, quiet("Brightness", 13), line7(part(BRIGHTS, 2))));
    const pill = (words, on, o) => t(words, 13, "semibold", { height: 32, clip: "capsule", color: on ? c.ground : c.ink, background: on ? c.ink : c.key, ...o });
    const chooser = HStack({ spacing: 8, height: 32, maxWidth: "infinity" }, big ? null : t(nameOf(note), 15, "bold", { ...P, ...LEFT }),
      Button({ action: "paint", args: { note: note.id }, label: own ? "Same as laptop" : "Same as laptop, chosen" }, pill("Same as laptop", !own, { width: 132 })),
      big ? Button({ action: "custom", label: isMix(own) ? "Custom, chosen" : "Custom" }, pill("Custom", isMix(own), { width: 88 })) : null, big ? Spacer({ minLength: 0 }) : null, round("x", "Close", "palette", { frameAlign: "trailing" }));
    const sub = note.title && note.sub, state = f === "large" ? sub || left : "On this note";
    const list = List({ id: "note" + note.id, spacing: 0 }, Header({ height: 32, padding: { trailing: medium ? 72 : wide ? 36 : 0 } },
      big ? quiet(wiping ? "Delete items" : state, 15, { ...P, contentTransition: "numericText", ...LEFT }) : name(nameOf(note), small ? 13 : 17), big && s.can ? round(wiping ? "x" : "trash", wiping ? "Stop deleting" : "Delete items", "deleting") : null), note.items.map(row), foot && !small ? ruled("more", foot) : foot);
    if (small) return VStack({ ...root, padding: { leading: 4, trailing: 4, bottom: 4 } }, list);
    if (medium && picking) return VStack({ ...root, spacing: 0, padding: { leading: 4, trailing: 4, bottom: 4 } }, chooser, Spacer({ minLength: 8 }), colours);
    if (medium) return ZStack({ ...root, align: "topTrailing", padding: { leading: 4, trailing: 4, bottom: 4 } }, list, HStack({ spacing: 4, height: 32 }, refresh(), palette({ frameAlign: "trailing" })));
    if (typing) {
      const w = wide ? (ctx.width - 72) / 2 : ctx.width - 40, one = Math.floor((w - 48) / 7 * 10) / 10, many = n => n * one + (n - 1) * 8;
      const face = (n, o) => ({ width: many(n), height: 36, background: c.key, cornerRadius: 10, ...o }), line = kids => HStack({ spacing: 8, ...LEFT }, kids), marks = !!s.typing?.marks, sheet4 = marks ? MARKS : LETTERS;
      const letter = k => Button({ action: "type", args: { key: marks ? k : k.toLowerCase() } }, t(k, 20, "semibold", face(1))), again = armedFor(ctx, "add", note.id, neat(s.draft ?? ""));
      const keys = VStack({ align: "leading", spacing: 8 }, sheet4.slice(0, 3).map(r => line([...r].map(letter))),
        line([...[...sheet4[3]].map(letter), Button({ action: "erase" }, Icon("backspace", { label: "Erase", font: 17, weight: "semibold", color: c.ink, ...face(2) }))]),
        line([Button({ action: "marks" }, t(marks ? "ABC" : "123", 17, "semibold", face(2))), Button({ action: "space" }, t("space", 17, "semibold", face(2))),
          Button({ action: "add", args: { note: note.id }, hidden: note.full }, t(again ? "Tap again" : "Add", 17, "bold", face(3, { color: c.ground, background: c.ink })))]));
      const draft = (s.draft ?? "").charAt(0).toUpperCase() + (s.draft ?? "").slice(1), long = draft.length > 22, bar = Rectangle({ fill: c.ink, width: 2, height: 24 });
      const field = VStack({ spacing: 4, height: 42, ...LEFT },
        HStack({ spacing: 2, height: 36, ...LEFT }, draft ? t(draft, long ? 15 : 20, "bold", { ...P, accentable: true, textAlign: "leading", lineLimit: long ? 2 : 1, minScale: 0.8 }) : null, long ? null : bar, draft ? null : quiet(note.full ? "This note is full" : s.typing?.sent ? "Added" : "New item", 20)), Rectangle({ fill: c.ink, height: 2, maxWidth: "infinity" }));
      const head = HStack({ spacing: 8, height: 32, maxWidth: "infinity" }, t(nameOf(note), 20, "bold", { ...P, minScale: 0.8, ...LEFT }), quiet(left, 15, { ...P, fixedSize: true }), round("x", "Close", "keyboard"), palette({ frameAlign: "trailing" }));
      // The last open items stay in sight, with the new ones at the end.
      const last5 = [...note.items.filter(x => !hit.has(x))].slice(-5), rows = xl ? VStack({ spacing: 0, maxWidth: "infinity" }, Array.from({ length: 5 }, (_, i) => last5[i]).map(x => ruled("", HStack({ spacing: 8, height: 35, ...LEFT }, t(x ? str(x.text) : " ", x && wide15(x.text) > (x.fresh ? 250 : 290) ? 13 : 15, "semibold", { ...P, lineLimit: 2, lineGap: 0, textAlign: "leading", ...LEFT }), x?.fresh ? quiet("Sent", 13) : null)))) : null;
      const pad = Spacer({ minLength: 0 });
      return wide ? HStack({ ...root, spacing: 32 }, VStack({ ...FULL, align: "leading", spacing: 0 }, head, pad, field, pad, keys), VStack(FULL, list)) : VStack({ ...root, align: "leading", spacing: 0, ...(xl ? {} : { padding: { leading: 4, trailing: 4, bottom: 4 } }) }, head, rows, pad, field, pad, keys);
    }
    const top = picking ? chooser : HStack({ spacing: 8, maxWidth: "infinity" }, name(nameOf(note), 20), wide ? null : refresh(), plus(), palette({ frameAlign: "trailing" }));
    if (f === "large") return VStack({ ...root, spacing: 0, align: "leading", padding: { leading: 4, trailing: 4, bottom: 4 } }, top, picking ? VStack({ height: mixing ? 194 : 84, maxWidth: "infinity", frameAlign: "bottom" }, colours) : null, list);
    const hero = VStack({ align: "leading", spacing: 8, ...LEFT }, quiet(sub || "Still open", 15, { ...P, minScale: 0.87 }), t(!total ? "No tasks" : open.length ? count(open.length, "task") + " left" : "All done", 34, "bold", { ...P, contentTransition: "numericText" }),
      Progress({ value: total - open.length, total: Math.max(total, 1), tint: c.ink, ...P }), quiet(total - open.length + " of " + total + " done", 15, P));
    return xl ? VStack({ ...root, spacing: 12, align: "leading" }, top, picking ? colours : hero, list)
      : HStack({ ...root, spacing: 32 }, VStack({ ...FULL, frameAlign: "topLeading", align: "leading", spacing: 12 }, top, picking ? colours : null, Spacer(), mixing ? null : hero), ZStack({ ...FULL, align: "topTrailing" }, list, refresh({ frameAlign: "trailing" })));
  },
  extraWide: ctx => widget.render(ctx),
  lockScreen: {
    circular: ctx => { const { open, total } = lookOf(ctx); return total ? Gauge({ value: total - open.length, max: total, valueLabel: String(open.length), label: "Tasks left", style: "circularCapacity", ...P }) : Icon("note", { font: 28, label: "No tasks" }); },
    // The title with what is left, then 2 open tasks: the first one, and the next one that fits on 1 line. A long first task takes both lines, or all the room.
    rectangular: ctx => {
      // All of it is a button: a tap by accident asks for new notes, and does not open Claude.
      const whole = x => Button({ action: "refresh", ...FULL, frameAlign: "leading" }, x);
      const { note, open, total } = lookOf(ctx), line = (v, o) => Text(String(v), { font: 15, lineLimit: 1, ...P, ...LEFT, ...o });
      const name = note ? nameOf(note) : "Sticky note", rows = total ? open : note ? note.items : [], room = total ? 126 : 142;
      const long = !!rows[0] && wide15(rows[0].text) > room, second = long ? null : rows.slice(1).find(x => wide15(x.text) <= room);
      // One that needs more than 2 lines gets the whole room.
      if (rows[0] && wide15(rows[0].text) > room * 1.9) return whole(line(rows[0].text, { font: 12, lineLimit: 4, minScale: 0.8, textAlign: "leading", ...FULL }));
      const left = open.length && wide15(name) < 118 ? open.length + " left" : "";
      // The badge stands right after the title. A title that has to shrink takes the rest of the line.
      const snug = !!left && wide15(name) + wide15(left) + 20 <= 146;
      const row = x => HStack({ spacing: 5, height: long ? 37 : 18, align: long ? "top" : "center", ...LEFT }, isTick(x) ? Icon("circle", { font: 12, weight: "bold", label: "Not done", padding: { top: long ? 3 : 0 } }) : null,
        line(x.text, long ? { font: wide15(x.text) > room * 1.7 ? 13 : 15, lineLimit: 2, textAlign: "leading" } : {}));
      return whole(VStack({ align: "leading", spacing: 1, ...FULL, frameAlign: "leading" },
        HStack({ spacing: 6, height: 19, ...LEFT }, line(name, { weight: "bold", ...(snug ? { maxWidth: undefined, fixedSize: true } : { minScale: 0.7 }) }),
          left ? Text(left, { font: 14, weight: "bold", lineLimit: 1, fixedSize: true, height: 19, padding: { horizontal: 7 }, background: { color: "white", opacity: 0.25 }, clip: "capsule", ...P }) : null, snug ? Spacer({ minLength: 0 }) : null),
        rows.length ? [rows[0], second].map(x => x ? row(x) : null) : line(total ? "All done" : "No tasks")));
    },
    inline: ctx => { const { open, total } = lookOf(ctx); return Text(!total ? "No tasks" : open.length ? count(open.length, "task") + " left" : "All tasks done", { ...P }); },
  },
};
