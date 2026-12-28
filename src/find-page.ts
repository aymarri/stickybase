import { letterOf } from "./browser-keys";
import { inkFor } from "./colour";
import { addDays, labelOf, today, watchDay } from "./dates";
import { el } from "./dom";
import { MAX_TEXT, type At, type Item } from "./model";
import { match, wordsOf, type Part } from "./search";

/** The names match `FoundNote` in src-tauri/src/find.rs. */
export interface FoundNote {
  id: number;
  /** Its title, or else the first thing on it. */
  name: string;
  title: string;
  subheading: string;
  background: string;
  items: Item[];
}

export interface Found {
  notes: FoundNote[];
  addTo: number | null;
  blocked: boolean;
}

export interface FindActions {
  load(): Promise<Found>;
  tick(note: number, item: At, done: boolean): Promise<void>;
  /** Without a note it makes a new one. Gives the note that the item is on. */
  add(note: number | null, text: string): Promise<number>;
  /** Shows the note on the desktop and closes this window. */
  go(note: number, item: At | null): Promise<void>;
  close(): void;
}

/** Enough to look through, and quick to show. */
const MOST = 200;
/** A longer item is shown from just before the first word that was found. */
const LONG = 240;
const NEW_NOTE = "new";
const LOOKS = "Looks through the titles and items of all your notes.";
const nameOf = (note: FoundNote) => note.name || "Blank note";

interface Dated {
  note: FoundNote;
  item: Item & { due: string };
  index: number;
}
/** Stays the same when the item moves to another place on its note. */
const dueKey = ({ note, item }: Dated) => JSON.stringify([note.id, item.due, item.text]);

export class FindPage {
  private readonly text = el("input", {
    type: "text",
    id: "add-text",
    maxlength: String(MAX_TEXT),
    placeholder: "Something to remember",
    autocomplete: "off",
    spellcheck: "false",
  });
  private readonly note = el("select", { "aria-label": "Note", change: () => (this.chosen = this.note.value) });
  private readonly addButton = el("button", { type: "submit" }, "Add");
  private readonly said = el("p", { class: "said", role: "status" });
  private readonly query = el("input", {
    type: "search",
    id: "find-text",
    placeholder: "Any word on your notes",
    autocomplete: "off",
    spellcheck: "false",
    input: () => this.show(),
  });
  private readonly count = el("p", { class: "hint", role: "status" });
  private readonly results = el("div", { class: "results" });
  private found: Found = { notes: [], addTo: null, blocked: false };
  /** The note that was picked here. Until then it is the one that was used last. */
  private chosen?: string;
  /** What was ticked in the list of what is due. It stays there, so that a mistake can be undone. */
  private readonly ticked = new Set<string>();

  constructor(root: HTMLElement, private readonly actions: FindActions) {
    root.replaceChildren(
      el(
        "form",
        {
          class: "add",
          submit: (e: Event) => {
            e.preventDefault();
            void this.add();
          },
        },
        el("label", { for: "add-text" }, "Add to a note"),
        el("div", { class: "row" }, this.text, this.note, this.addButton),
        this.said,
      ),
      el("label", { for: "find-text" }, "Find"),
      this.query,
      this.count,
      this.results,
    );
    watchDay(() => this.show());
  }

  /** Forgets what was typed, but not the note that was picked. */
  reset(): void {
    this.text.value = this.query.value = "";
    this.ticked.clear();
    this.say("");
    this.show();
  }

  focus(field: "find" | "add"): void {
    const box = field === "add" ? this.text : this.query;
    box.focus();
    box.select();
  }

  /** Returns true when it used the key. */
  onKey(e: KeyboardEvent): boolean {
    if (e.isComposing) return false;
    if (e.key === "Escape") this.actions.close();
    else if ((e.ctrlKey || e.metaKey) && !e.altKey && letterOf(e) === "f") this.focus("find");
    else return false;
    return true;
  }

  async refresh(): Promise<void> {
    this.found = await this.actions.load();
    this.showNotes();
    this.show();
    if (this.found.blocked) this.say("Your notes could not be opened. The note on your desktop says why.");
  }

  private say(message: string): void {
    this.said.textContent = message;
  }

  private showNotes(): void {
    const { notes, addTo, blocked } = this.found;
    const ids = [...notes.map((note) => String(note.id)), NEW_NOTE];
    const now = [this.chosen, String(addTo)].find((id) => id && ids.includes(id)) ?? ids[0]!;
    // Changing a list that is open would close it.
    const options = [...notes.map(nameOf), "A new note"].map((name, i) => [ids[i]!, name] as const);
    const same = JSON.stringify(options) === this.note.dataset.shows;
    if (!same) {
      this.note.dataset.shows = JSON.stringify(options);
      this.note.replaceChildren(...options.map(([value, name]) => el("option", { value }, name)));
    }
    if (this.note.value !== now) this.note.value = now;
    this.text.disabled = this.note.disabled = this.addButton.disabled = this.query.disabled = blocked;
  }

  private async add(): Promise<void> {
    const text = this.text.value.trim();
    if (!text || this.addButton.disabled) return;
    const note = this.note.value === NEW_NOTE ? null : Number(this.note.value);
    this.addButton.disabled = true;
    try {
      const id = await this.actions.add(note, text);
      this.chosen = String(id);
      // Someone may already be typing the next one.
      if (this.text.value.trim() === text) this.text.value = "";
      await this.refresh();
      const where = this.found.notes.find((n) => n.id === id);
      this.say(note === null ? "Added to a new note." : `Added to ${where ? nameOf(where) : "your note"}.`);
    } catch (problem) {
      this.say(String(problem));
    } finally {
      this.addButton.disabled = this.found.blocked;
    }
  }

  /** Shows what fits the words, or what is due while there are none. */
  private show(): void {
    const words = wordsOf(this.query.value);
    const kept = document.activeElement?.closest<HTMLElement>("[data-key]")?.dataset.key;
    if (words.length) this.showFound(words);
    else this.showDue();
    if (kept) [...this.results.querySelectorAll<HTMLElement>("[data-key]")].find((e) => e.dataset.key === kept)?.focus();
  }

  /** Every item with a date that is not done yet, from all notes, the most overdue first. */
  private showDue(): void {
    const all: Dated[] = [];
    for (const note of this.found.notes)
      note.items.forEach((item, index) => {
        if (!item.due || !item.text.trim()) return;
        const dated = { note, item: { ...item, due: item.due }, index };
        if (!item.done || this.ticked.has(dueKey(dated))) all.push(dated);
      });
    // Text in this form sorts by date.
    all.sort((a, b) => (a.item.due < b.item.due ? -1 : a.item.due > b.item.due ? 1 : 0));
    const now = today();
    const next = addDays(now, 1);
    const shown = all.slice(0, MOST);
    const groups: [name: string, has: (due: string) => boolean][] = [
      ["Late", (due) => due < now],
      ["Today", (due) => due === now],
      ["Tomorrow", (due) => due === next],
      ["Later", (due) => due > next],
    ];
    this.results.replaceChildren(
      ...groups.flatMap(([name, has]) => {
        const rows = shown.filter(({ item }) => has(item.due));
        if (!rows.length) return [];
        // In these two, every row would say the same as the heading.
        const withLabel = name === "Late" || name === "Later";
        const list = el("ul", {}, ...rows.map((dated) => this.dueRow(dated, withLabel)));
        return [el("section", { class: `due ${name.toLowerCase()}`, "aria-label": name }, el("header", {}, el("h2", {}, name)), list)];
      }),
    );
    const notes = new Set(all.map(({ note }) => note.id)).size;
    this.count.textContent = all.length
      ? `${many(all.length, "item")} with a date, on ${many(notes, "note")}.${all.length > MOST ? ` These are the first ${MOST}.` : ""}`
      : LOOKS;
  }

  private dueRow(dated: Dated, withLabel: boolean): HTMLElement {
    const { note, item, index } = dated;
    const row = this.row(note, item, index, [], dueKey(dated), withLabel);
    const from = el("span", { class: "from" }, nameOf(note));
    from.style.background = note.background;
    from.style.color = inkFor(note.background);
    row.querySelector(".tags")!.append(from);
    return row;
  }

  /** Shows what fits the words, grouped by note. */
  private showFound(words: string[]): void {
    let [items, shown, inNotes] = [0, 0, 0];
    const groups: HTMLElement[] = [];
    for (const note of this.found.notes) {
      const rows: HTMLElement[] = [];
      note.items.forEach((item, index) => {
        const parts = match(item.text, words);
        if (!parts) return;
        items += 1;
        if (shown >= MOST) return;
        shown += 1;
        rows.push(this.row(note, item, index, parts, `${note.id}-${index}`));
      });
      const heading = [note.title, note.subheading].some((text) => match(text, words));
      if (rows.length || heading) {
        inNotes += 1;
        groups.push(this.group(note, rows, words));
      }
    }
    this.results.replaceChildren(...groups);
    this.count.textContent = this.summary(items, inNotes);
  }

  private summary(items: number, notes: number): string {
    if (!notes) return "Nothing found.";
    const more = items > MOST ? ` These are the first ${MOST}. Type more to find fewer.` : "";
    return `${items ? `${many(items, "item")} in ` : ""}${many(notes, "note")}.${more}`;
  }

  private group(note: FoundNote, rows: HTMLElement[], words: string[]): HTMLElement {
    const name = nameOf(note);
    const inName = match(name, words) ?? [];
    const go = el(
      "button",
      {
        type: "button",
        "data-key": `${note.id}`,
        title: "Show this note on your desktop",
        "aria-label": `Show ${name} on your desktop`,
        click: () => void this.go(note.id, null),
      },
      "Show note",
    );
    const heading = el("header", {}, el("h2", {}, ...marked(name, inName)), go);
    heading.style.background = note.background;
    heading.style.color = inkFor(note.background);
    // A subheading that was found has no other place.
    const under = note.subheading !== name && match(note.subheading, words);
    return el(
      "section",
      { "aria-label": name },
      heading,
      ...(under ? [el("p", { class: "hint" }, ...marked(note.subheading, under))] : []),
      el("ul", {}, ...rows),
    );
  }

  private row(note: FoundNote, item: Item, index: number, parts: Part[], key: string, withLabel = true): HTMLElement {
    const at: At = { index, text: item.text };
    const text = el(
      "button",
      {
        type: "button",
        class: "text",
        "data-key": `${key}-text`,
        title: "Show this on your desktop",
        click: () => void this.go(note.id, at),
      },
      ...excerpt(item.text, parts),
    );
    if (item.kind === "text") return el("li", {}, text);
    const tick = el("input", {
      type: "checkbox",
      "data-key": key,
      "aria-label": item.text.slice(0, LONG),
      change: () => {
        if (item.due) this.ticked.add(key);
        void this.tick(note.id, at, tick.checked);
      },
    });
    tick.checked = item.done;
    const tags = el("span", { class: "tags" });
    const row = el("li", { class: item.done ? "done" : "" }, tick, text, tags);
    if (item.due && withLabel) {
      const { text, full, late } = labelOf(item.due, item.done, today());
      tags.append(el("span", { class: late ? "label late" : "label", title: full }, text));
    }
    return row;
  }

  private async tick(note: number, item: At, done: boolean): Promise<void> {
    try {
      await this.actions.tick(note, item, done);
      this.say("");
    } catch (problem) {
      this.say(String(problem));
    }
    await this.refresh();
  }

  private async go(note: number, item: At | null): Promise<void> {
    try {
      await this.actions.go(note, item);
    } catch (problem) {
      this.say(String(problem));
      await this.refresh();
    }
  }
}

const many = (n: number, what: string) => `${n} ${what}${n === 1 ? "" : "s"}`;

/** The text, with the parts that were found marked. */
function marked(text: string, parts: Part[]): (Node | string)[] {
  const out: (Node | string)[] = [];
  let done = 0;
  for (const [start, end] of parts) {
    out.push(text.slice(done, start), el("mark", {}, text.slice(start, end)));
    done = end;
  }
  out.push(text.slice(done));
  return out;
}

function excerpt(text: string, parts: Part[]): (Node | string)[] {
  if (text.length <= LONG) return marked(text, parts);
  const first = parts[0]?.[0] ?? 0;
  const start = first < LONG / 2 ? 0 : text.lastIndexOf(" ", first - 40) + 1 || first;
  const end = start + LONG;
  const inside = parts
    .filter(([from]) => from >= start && from < end)
    .map(([from, to]): Part => [from - start, Math.min(to, end) - start]);
  return [start ? "… " : "", ...marked(text.slice(start, end), inside), end < text.length ? " …" : ""];
}
