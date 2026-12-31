// Stickybase test: a note from Google Drive, with Done on each line. A tap makes 1 new tick file, and changes nothing else.
const NOTE = "stickybase-test-note.txt", TICK = "stickybase-tick-", KEEP = 30;
const GROUND = "#2B2A3D", SLIP = "#3F3D5A", WELL = "#232231", KEY = "#5C5985", INK = "#F1F0FA", GRAY = "#F1F0FAB3", MUTED = "#F1F0FA99", LILAC = "#C6C1F7";
const FULL = { maxWidth: "infinity", maxHeight: "infinity" }, LEFT = { maxWidth: "infinity", frameAlign: "leading" }, P = { privacy: true };
const root = { containerBackground: { linear: [GROUND, GROUND] }, tint: LILAC, color: INK, design: "rounded", lineGap: 3, padding: 0, ...FULL };
const t = (s, font, weight, o = {}) => Text(String(s), { font, weight, color: INK, lineLimit: 1, ...o });
const count = (n, one, many = one + "s") => n + " " + (+n === 1 ? one : many);

// The local time with its offset: "2026-12-31T14:05:09+01:00"
const stamp = ms => {
  const off = -new Date(ms).getTimezoneOffset(), two = n => String(Math.floor(Math.abs(n))).padStart(2, "0");
  return new Date(ms + off * 60000).toISOString().slice(0, 19) + (off < 0 ? "-" : "+") + two(off / 60) + ":" + two(off % 60);
};
// The first line is the title. The same line twice gets 2 ids.
const parse = text => {
  const lines = text.replace(/^\uFEFF/, "").split(/\r?\n/).map(x => x.trim()).filter(Boolean), seen = {};
  return { title: lines[0] ?? "", items: lines.slice(1).map(name => { seen[name] = (seen[name] ?? 0) + 1; return { id: name + "#" + seen[name], name }; }) };
};
const isDone = (s, x) => s.done[x.id] != null;
const openOf = s => s.items.filter(x => !isDone(s, x));

widget = {
  layout: 2,
  initialState: { title: "", items: [], done: {}, folder: "", missing: false, at: 0, armed: null },
  refreshMinutes: 30,
  leftOut: { small: ["refresh"] },
  async load(ctx) {
    const s = ctx.state;
    const { data: found } = await connector.call("search_files", { query: "title = '" + NOTE + "' and owner = 'me'", orderBy: "modifiedTime desc", pageSize: 5, excludeContentSnippets: true });
    if (!found || typeof found !== "object" || (found.files !== undefined && !Array.isArray(found.files))) throw new Error("search_files gave another shape");
    const file = (found.files ?? []).find(x => x && x.id && x.title === NOTE);
    if (!file) { s.missing = true; s.title = ""; s.items = []; s.at = ctx.now; return; }
    const { data: read } = await connector.call("read_file_content", { fileId: file.id });
    if (!read || typeof read !== "object") throw new Error("read_file_content gave another shape");
    const text = typeof read.fileContent === "string" ? read.fileContent : "";
    // Drive gives an empty text for a file that is seconds old. That is no empty note.
    if (!text.trim() && Number(file.fileSize) > 3) throw new Error("Drive has not read the note yet");
    const note = parse(text), items = note.items.slice(0, KEEP);
    s.title = note.title; s.items = items; s.folder = file.parentId ?? ""; s.missing = false; s.at = ctx.now;
    s.done = Object.fromEntries(items.filter(x => s.done[x.id] != null).map(x => [x.id, s.done[x.id]]));
  },
  timeline(ctx) { const until = ctx.state.armed?.until; return until > ctx.now ? [{ at: until, state: { armed: null } }] : []; },
  actions: {
    async refresh(ctx) { await widget.load(ctx); },
    async done(ctx, a) {
      const s = ctx.state, item = s.items.find(x => x.id === a.id);
      if (!item || isDone(s, item)) return;
      if (!s.folder) throw new Error("The folder of the note is not known");
      // The second tap must send the very same input, so the time of the first tap is kept.
      const again = s.armed?.id === item.id && s.armed.until > ctx.now, at = again ? s.armed.at : ctx.now;
      try {
        await connector.call("create_file", { title: TICK + item.name + ".txt", parentId: s.folder, contentMimeType: "text/plain", disableConversionToGoogleType: true, textContent: item.name + "\n" + stamp(at) + "\n" });
      } catch (e) { if (!e.confirm) throw e; s.armed = { id: item.id, at, until: ctx.now + 20000 }; return; }
      s.done[item.id] = at; s.armed = null;
    },
  },
  render(ctx) {
    const f = ctx.family, s = ctx.state, small = f === "small", medium = f === "medium", wide = f === "extraWide", xl = f === "extraLarge";
    const refresh = o => Button({ action: "refresh" }, Icon("arrow-clockwise", { label: "Refresh", font: 17, color: GRAY, width: 32, height: 32, ...o }));
    if (!s.items.length) {
      const [big, note, icon] = s.missing ? ["Note not found", "Google Drive", "file"] : ctx.loadError ? ["No note now", "Not loaded", "cloud-slash"] : !s.at ? ["Opening", "Your note", "note"] : ["No tasks", "The note is empty", "note"];
      return VStack({ ...root, padding: 4, align: "leading", spacing: 4 },
        HStack({ align: "top", maxWidth: "infinity" }, Icon(icon, { font: 28, style: "duotone", color: INK, fill: LILAC }), Spacer(), small ? null : refresh({ frameAlign: "topTrailing" })),
        Spacer(), t(note, 15, "regular", { color: GRAY }), t(big, small ? 17 : 28, "bold", { accentable: true, lineLimit: 2, textAlign: "leading" }));
    }
    const open = openOf(s), size = small ? 15 : medium ? 15 : 17;
    const key = (x, o) => {
      const on = s.armed?.id === x.id && s.armed.until > ctx.now;
      return Button({ action: "done", args: { id: x.id } }, t(on ? "Tap again" : "Done", 15, "semibold", { color: on ? GROUND : INK, background: on ? INK : KEY, clip: "capsule", width: 88, height: 32, ...o }));
    };
    const ticked = o => HStack({ spacing: 6, width: 88, height: 32, ...o }, Icon("check", { font: 17, weight: "semibold", color: LILAC }), t("Done", 15, "regular", { color: GRAY }));
    const name = (x, o) => t(x.name, size, isDone(s, x) ? "regular" : "medium", { ...P, color: isDone(s, x) ? MUTED : INK, lineLimit: 2, textAlign: "leading", ...LEFT, ...o });
    // An open task is a slip. A done one sinks into the sheet.
    const slip = (x, height) => ({ height, ...LEFT, background: isDone(s, x) ? WELL : SLIP, cornerRadius: 14 });
    const room = ctx.height - 64 - (xl ? 156 : 0), n = small ? 1 : medium ? 2 : Math.min(xl ? 6 : 5, Math.max(3, s.items.length));
    const h = Math.min(small ? 200 : 100, Math.floor(room / n));
    const row = x => small
      ? VStack({ ...slip(x, h), align: "leading", spacing: 0, padding: 12 }, name(x), Spacer({ minLength: 0 }), isDone(s, x) ? ticked({ width: undefined, ...LEFT }) : key(x, { width: undefined, maxWidth: "infinity" }))
      : VStack({ height: h, maxWidth: "infinity", frameAlign: "bottom" }, HStack({ ...slip(x, h - (medium ? 4 : 6)), spacing: 12, padding: { leading: 12, trailing: medium ? 6 : 12 } }, name(x), isDone(s, x) ? ticked() : key(x)));
    const rows = small ? [...open, ...s.items.filter(x => isDone(s, x))] : s.items;
    const list = ZStack({ align: "topTrailing", ...FULL },
      List({ id: "note", spacing: 0 }, Header({ height: 32, padding: { leading: 4, trailing: small ? 0 : 36 } }, t(s.title, 20, "bold", { ...P, minScale: 0.7, accentable: true, ...LEFT }), small || xl || wide ? null : t(open.length ? open.length + " left" : "All done", 20, "regular", { color: GRAY, fixedSize: true, contentTransition: "numericText" })), rows.map(row)),
      small ? null : refresh({ frameAlign: "trailing", padding: { trailing: 4 } }));
    if (!xl && !wide) return VStack({ ...root }, list);
    const hero = VStack({ align: "leading", spacing: 8, padding: 4, ...LEFT }, t(open.length ? "Left to do" : "Nothing left", 15, "regular", { color: GRAY }),
      t(open.length ? count(open.length, "task") : "All done", 48, "bold", { ...P, contentTransition: "numericText", accentable: true }),
      Progress({ value: s.items.length - open.length, total: s.items.length, tint: LILAC, ...P }),
      t(s.items.length - open.length + " of " + s.items.length + " done", 15, "regular", { ...P, color: GRAY }));
    return xl ? VStack({ ...root, spacing: 16 }, hero, list)
      : HStack({ ...root, spacing: 32 }, VStack({ ...FULL, frameAlign: "leading" }, hero), VStack(FULL, list));
  },
  extraWide: ctx => widget.render(ctx),
  lockScreen: {
    circular: ctx => { const s = ctx.state, n = s.items.length; return n ? Gauge({ value: n - openOf(s).length, max: n, valueLabel: String(openOf(s).length), label: "Tasks left", style: "circularCapacity", ...P }) : Icon("note", { font: 28, label: "No tasks" }); },
    rectangular: ctx => { const s = ctx.state, open = openOf(s);
      return VStack({ align: "leading", spacing: 0, ...LEFT }, t(s.title || "Note", 15, "semibold", { ...P, color: undefined }),
        t(open[0]?.name ?? (s.items.length ? "All done" : "No tasks"), 15, "regular", { ...P, color: undefined }),
        s.items.length ? t(open.length + " left", 15, "regular", { ...P, color: "secondary" }) : null); },
    inline: ctx => { const s = ctx.state; return Text(!s.items.length ? "No tasks" : openOf(s).length ? count(openOf(s).length, "task") + " left" : "All tasks done", { ...P }); },
  },
};
