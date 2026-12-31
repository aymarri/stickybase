import { COMMAND, letterOf } from "./browser-keys";
import { caretOf, indexAt } from "./caret";
import { inkFor, softShare } from "./colour";
import { dateChoice } from "./date-choice";
import { today, watchDay } from "./dates";
import { el, fit, icon } from "./dom";
import { shown } from "./find-keys";
import { History } from "./history";
import { ItemList, sameItem } from "./items";
import { MAX_TEXT, nameOf, type At, type Change, type Content, type NoteView, type Problem, type Style } from "./model";
import { plainText } from "./plain-text";
import { stylePanel } from "./style-panel";

/** What a note asks the app to do. */
export interface Actions {
  /** `settled` has the numbers of what a phone asked for and what is now in it. */
  save(content: Content, settled: string[]): Promise<void>;
  newNote(): void;
  delete(): Promise<boolean>;
  undoDelete(): Promise<boolean>;
  close(): void;
  fonts(): Promise<string[]>;
  drag(): void;
  /** The same for a label, which was taken hold of at this place in it. */
  dragLabel(x: number, y: number): void;
  resize(corner: string): void;
  /** Moves and grows the note, for the keyboard. */
  nudge(x: number, y: number, wider: number, taller: number): void;
  /** Makes the window as small as a label, or as big as the note again. */
  shrink(shrunk: boolean): void;
  /** Makes the window see-through, or solid again, for this look. */
  seeThrough(style: Style): void;
  nextNote(): void;
  help(): void;
  /** Opens the Settings page. */
  settings(): void;
  copy(text: string): Promise<void>;
  /** Opens "Find or add". */
  find(): void;
  /** Opens a web address in the browser. */
  openLink(address: string): Promise<void>;
}

/** Everything that Undo can change. The look and the padlock stay as they are. */
type Undoable = Omit<Content, "style" | "locked">;

/** Where the keyboard was, counted over the title, the subheading and then the items. */
interface Cursor {
  box: number;
  start: number;
  end: number;
}

/** Each kind of message has its own line, so that one never hides another. */
type MessageKind = "tip" | "save-error" | "notice" | "undo" | "copied";

/** A line above the items that can be hidden. Its text is kept while it is hidden. */
interface Heading {
  box: HTMLTextAreaElement;
  row: HTMLElement;
  /** Shown only while the heading is hidden. */
  show: HTMLButtonElement;
}

const SAVE_DELAY = 250;
const UNDO_SECONDS = 10;
/** Shorter for a whole note, because the icon's menu can bring it back later. */
const UNDO_NOTE_SECONDS = 5;
const FOUND_SECONDS = 2;
const COPIED_SECONDS = 3;
/** The second click of a double click, in milliseconds. */
const DOUBLE_CLICK = 500;
/** A person's hand moves a little during a click. Further than this, in pixels, it is a drag. */
const STILL = 4;
/** The height of the strip along the top, and the space below a choice, in pixels. */
const BAR = 28;
const EDGE = 4;

export class NoteEditor {
  private readonly title: Heading;
  private readonly subheading: Heading;
  private readonly items: ItemList;
  private readonly lock: HTMLButtonElement;
  private readonly styleButton: HTMLButtonElement;
  private readonly undoButton: HTMLButtonElement;
  private readonly redoButton: HTMLButtonElement;
  private readonly shrinkButton: HTMLButtonElement;
  private readonly finished: HTMLElement;
  /** All that can be seen of the note while it is shrunk. */
  private readonly label = el("button", { type: "button", class: "label" });
  private shrunk = false;
  /** When it last became a label or opened, and where the cursor was before that. */
  private turnedAt = -DOUBLE_CLICK;
  private wasAt: Cursor | null = null;
  private notSaved = false;
  private readonly messages = el("div", { class: "messages", role: "status" });
  private readonly history: History<Undoable, Cursor | null>;
  private readonly blocked: boolean;
  /** Stops everything this note listens to, when another copy of the notes replaces it. */
  private readonly gone = new AbortController();
  /** Where the cursor was before the change that is about to happen. */
  private before: Cursor | null = null;
  private composing = false;
  /** Goes up when typing stops being in one go, for example after a click somewhere else. */
  private run = 0;
  private runEnd: Cursor | null = null;
  /** How far across the cursor stays while it goes up or down through the items. */
  private column?: number;
  /** The End key can leave the cursor at the end of a wrapped line. */
  private pressedEnd = false;
  private undoTimer?: number;
  private style: Style;
  private locked: boolean;
  private panel?: HTMLElement;
  /** The choice of a date that is open, and the item it is for. */
  private dates?: { choice: HTMLElement; row: HTMLElement; cursor: [number, number] };
  private saveTimer?: number;
  /** The numbers of what a phone asked for and this note did, so that nothing happens twice. */
  private readonly asked = new Set<string>();
  /** Those that go along with the next save. */
  private settled: string[] = [];
  private closeTimer?: number;
  private foundTimer?: number;
  private copiedTimer?: number;

  constructor(
    private readonly root: HTMLElement,
    view: NoteView,
    private readonly actions: Actions,
  ) {
    const { content } = view;
    this.style = content.style;
    this.locked = content.locked;
    this.blocked = view.blocked;
    root.classList.remove("deleted", "shrunk");
    this.title = this.heading("Title", content.title);
    this.subheading = this.heading("Subheading", content.subheading);
    this.setHidden(this.title, content.hideTitle);
    this.setHidden(this.subheading, content.hideSubheading);
    this.items = new ItemList(content.items, {
      changed: (how) => this.changed(how),
      willRemove: (box) => {
        // The cross was clicked while the cursor was somewhere else.
        const [end, index] = [box.value.length, this.allBoxes().indexOf(box)];
        if (this.before?.box !== index) this.before = { box: index, start: end, end };
      },
      removed: (message, putBack) => this.offerUndo(message, putBack),
      say: (message) => this.say("notice", message),
      openLink: (address) => {
        actions.openLink(address).catch(() => this.say("notice", "The link could not be opened."));
      },
      chooseDate: (row, now, set) => this.openDates(row, now, set),
    });
    this.items.finishedLast = content.finishedLast;
    this.history = new History<Undoable, Cursor | null>(this.undoable(), sameNote);
    const button = (name: string, picture: Parameters<typeof icon>[0], click: () => void) =>
      el("button", { type: "button", title: name, "aria-label": name, click }, icon(picture));
    this.styleButton = button("Look and layout", "style", () => this.togglePanel());
    this.styleButton.setAttribute("aria-expanded", "false");
    this.lock = button("", "unlocked", () => {
      this.locked = !this.locked;
      this.showLock();
      this.save();
    });
    this.undoButton = button("Undo", "undo", () => this.undo());
    this.redoButton = button("Redo", "redo", () => this.redo());
    this.shrinkButton = button("Shrink note", "shrink", () => this.shrink(true));
    this.shrinkButton.title += ` (${COMMAND}+M)`;
    // The keyboard has its own keys for these, so they are not in the way of the Tab key.
    const again = COMMAND === "Cmd" ? "Shift+Z" : "Y";
    for (const [b, keys] of [[this.undoButton, "Z"], [this.redoButton, again]] as const) {
      b.tabIndex = -1;
      b.title += ` (${COMMAND}+${keys})`;
    }
    this.finished = el(
      "div",
      { class: "adders finished" },
      el("button", { type: "button", click: () => this.items.clearFinished() }, "Clear finished"),
      el("button", { type: "button", click: () => this.items.untickAll() }, "Untick all"),
    );
    if (this.blocked) {
      root.replaceChildren(this.bar(), el("p", { class: "blocked", role: "alert" }, view.notice ?? ""));
      this.applyStyle();
      return;
    }

    root.replaceChildren(
      this.bar(
        this.undoButton,
        this.redoButton,
        this.shrinkButton,
        button("New note", "plus", () => actions.newNote()),
        this.styleButton,
        this.lock,
        button("Delete note", "bin", () => void this.delete()),
      ),
      el(
        "div",
        { class: "body", keydown: (e: KeyboardEvent) => this.onArrow(e) },
        this.title.row,
        this.subheading.row,
        this.items.root,
        el(
          "div",
          { class: "adders" },
          el("button", { type: "button", click: () => this.items.add("tick") }, icon("plus"), "Item"),
          el("button", { type: "button", click: () => this.items.add("text") }, icon("plus"), "Text"),
          this.title.show,
          this.subheading.show,
        ),
        this.finished,
      ),
      this.messages,
      el("div", {
        class: "corner",
        "aria-hidden": "true",
        mousedown: (e: MouseEvent) => {
          e.preventDefault();
          if (e.button === 0 && !this.locked) actions.resize("SouthEast");
        },
      }),
      this.label,
    );
    this.showLock();
    this.applyStyle();
    this.refresh();
    this.listen();
    this.listenToLabel();
    if (view.shrunk) this.showShrunk(true);
    if (view.tip) this.say("tip", `Press ${shown(view.tip)} in any app to find something or add an item.`);
    if (view.notice) {
      this.shrink(false);
      this.say("notice", view.notice);
    }
  }

  /** Must be called before another editor takes over the page. Nothing is saved after this. */
  close(): void {
    this.gone.abort();
    this.items.stopMoving();
    for (const timer of [this.saveTimer, this.closeTimer, this.undoTimer, this.copiedTimer]) clearTimeout(timer);
    this.saveTimer = undefined;
  }

  private listen(): void {
    // Before anything else sees the event, because a change can move the cursor.
    const first = { capture: true, signal: this.gone.signal };
    const note = () => {
      if (!this.composing) this.before = this.cursor();
    };
    for (const type of ["keydown", "pointerdown", "beforeinput", "paste", "cut", "drop"])
      this.root.addEventListener(type, note, first);
    this.root.addEventListener("keydown", (e) => {
      if (!e.isComposing) this.composing = false;
      if (e.key !== "ArrowUp" && e.key !== "ArrowDown") {
        this.column = undefined;
        this.pressedEnd = e.key === "End";
      }
    }, first);
    this.root.addEventListener("pointerdown", () => ((this.column = undefined), (this.pressedEnd = false)), first);
    // Typing in Japanese, Chinese or Korean becomes one step once the word is confirmed.
    this.root.addEventListener("compositionstart", () => (this.composing = true), first);
    this.root.addEventListener("compositionend", () => {
      this.composing = false;
      this.changed({ typing: true });
    }, { signal: this.gone.signal });
    // The browser's own undo, for example from its right-click menu.
    this.root.addEventListener("beforeinput", (e) => {
      if (e.inputType !== "historyUndo" && e.inputType !== "historyRedo") return;
      e.preventDefault();
      if (e.inputType === "historyUndo") this.undo();
      else this.redo();
    }, { signal: this.gone.signal });
    // A click or the Tab key somewhere else on the note closes the choice of a date.
    const elsewhere = (to: EventTarget | null) => {
      if (this.dates && to instanceof Node && !this.dates.choice.contains(to)) this.closeDates(false);
    };
    this.root.addEventListener("pointerdown", (e) => elsewhere(e.target), first);
    this.root.addEventListener("focusin", (e) => elsewhere(e.target), first);
    // Someone can leave a note open for weeks without touching it.
    this.gone.signal.addEventListener("abort", watchDay(() => {
      this.items.newDay();
      this.showLabel();
    }));
  }

  /** A click opens the note, and dragging moves the label. A drag must never open it. */
  private listenToLabel(): void {
    let from: { x: number; y: number } | undefined;
    let held = { x: 0, y: 0 };
    const isFar = (e: MouseEvent) =>
      from !== undefined && Math.hypot(e.screenX - from.x, e.screenY - from.y) > STILL;
    let moved = false;
    // A label is so low that a quick pointer has left it before it moves for the first time.
    this.label.addEventListener("pointerdown", (e) => this.label.setPointerCapture?.(e.pointerId));
    this.label.addEventListener("mousedown", (e) => {
      held = { x: e.clientX, y: e.clientY };
      from = e.button === 0 ? { x: e.screenX, y: e.screenY } : undefined;
      moved = false;
    });
    this.label.addEventListener("mousemove", (e) => {
      if (moved || !(e.buttons & 1) || !isFar(e)) return;
      moved = true;
      // From here on the system moves the window, and this page hears nothing until it is done.
      if (!this.locked) this.actions.dragLabel(held.x, held.y);
    });
    this.label.addEventListener("click", (e) => {
      // Without a detail it comes from the keyboard.
      if (e.detail === 0 || (!moved && !isFar(e))) this.shrink(false);
    });
    this.label.addEventListener("keydown", (e) => {
      if (!e.shiftKey) this.onMoverKey(e);
    });
    // The second click of a double click must not press what is under the pointer by then.
    const late = (e: MouseEvent) => {
      if (e.detail === 0 || performance.now() - this.turnedAt > DOUBLE_CLICK) return;
      e.preventDefault();
      e.stopPropagation();
    };
    for (const type of ["mousedown", "click"] as const)
      this.root.addEventListener(type, late, { capture: true, signal: this.gone.signal });
  }

  /** Makes the note a small label where it is, or opens it again. */
  shrink(shrunk: boolean): void {
    if (this.blocked || this.isDeleted() || this.isBusy() || shrunk === this.shrunk) return;
    this.showShrunk(shrunk);
    this.actions.shrink(shrunk);
  }

  /** Only the page. The window has changed already, or is about to. */
  showShrunk(shrunk: boolean): void {
    if (this.blocked || shrunk === this.shrunk) return;
    if (shrunk) {
      this.closeDates(false);
      if (this.panel) this.togglePanel();
      this.wasAt = this.cursor();
    }
    this.shrunk = shrunk;
    this.turnedAt = performance.now();
    this.root.classList.toggle("shrunk", shrunk);
    this.showLabel();
    if (shrunk) return this.label.focus();
    this.fitAll();
    const box = this.wasAt && this.allBoxes()[this.wasAt.box];
    if (!box || box.hidden) return this.shrinkButton.focus();
    box.focus();
    box.setSelectionRange(this.wasAt!.start, this.wasAt!.end);
  }

  /** The name of the note, how many items are left, and whether something is late. */
  private showLabel(): void {
    if (!this.shrunk) return;
    const note = this.undoable();
    const items = note.items.filter((item) => item.kind === "tick" && item.text.trim());
    const left = items.filter((item) => !item.done);
    const isLate = left.some((item) => item.due && item.due < today());
    const name = nameOf(note) || "Empty note";
    const count = left.length === 1 ? "1 item left" : `${left.length} items left`;
    const parts: string[] = [name];
    const seen: Node[] = [el("span", { class: "name" }, name)];
    if (isLate) {
      parts.push("something is late");
      seen.push(el("span", { class: "late-dot" }));
    }
    if (this.notSaved) {
      parts.push("not saved");
      seen.push(el("b", {}, "Not saved"));
    } else if (items.length > 0) {
      parts.push(left.length ? count : "all done");
      seen.push(left.length ? el("span", { class: "left" }, String(left.length)) : icon("check"));
    }
    this.label.replaceChildren(...seen);
    this.label.title = `${parts.join(", ")}. Click to open.`;
    this.label.setAttribute("aria-label", `${parts.join(", ")}. Open note`);
  }

  /** Keys that work anywhere in the note. Returns true when it used the key. */
  onKey(e: KeyboardEvent): boolean {
    const letter = (e.ctrlKey || e.metaKey) && !e.altKey ? letterOf(e) : "";
    if (letter === "m" && !e.shiftKey) this.shrink(!this.shrunk);
    // Nobody could see what these change on a label.
    else if (this.shrunk && /^[zyc]$/.test(letter)) return false;
    else if (letter === "z" && !e.shiftKey) this.undo();
    else if (letter === "y" || letter === "z") this.redo();
    else if (e.key === "F1") this.actions.help();
    else if (e.key === "Tab" && e.ctrlKey) this.actions.nextNote();
    else if (letter === "n" && !e.shiftKey) this.actions.newNote();
    else if (letter === "f" && !e.shiftKey) this.actions.find();
    else if (letter === "c" && e.shiftKey) void this.copy();
    else return false;
    return true;
  }

  read(): Content {
    return { ...this.undoable(), style: this.style, locked: this.locked };
  }

  private undoable(before?: Undoable): Undoable {
    return {
      title: this.title.box.value,
      subheading: this.subheading.box.value,
      hideTitle: Boolean(this.title.box.hidden),
      hideSubheading: Boolean(this.subheading.box.hidden),
      items: this.items.read(before?.items),
      finishedLast: this.items.finishedLast,
    };
  }

  fitAll(): void {
    fit(this.title.box, this.subheading.box);
    this.items.fitAll();
    this.placeDates();
  }

  undo(): void {
    if (this.isDeleted()) this.root.querySelector<HTMLButtonElement>(".undo button")!.click();
    else if (!this.isBusy()) this.show(this.history.undo());
  }

  redo(): void {
    if (!this.isDeleted() && !this.isBusy()) this.show(this.history.redo());
  }

  private isDeleted(): boolean {
    return this.root.classList.contains("deleted");
  }

  /** In the middle of a word that is not confirmed yet, or of dragging an item. */
  private isBusy(): boolean {
    return this.composing || this.items.isDragging;
  }

  private show(step: { state: Undoable; cursor: Cursor | null } | undefined): void {
    if (!step) return;
    this.closeDates(false);
    const { state, cursor } = step;
    this.title.box.value = state.title;
    this.subheading.box.value = state.subheading;
    this.setHidden(this.title, state.hideTitle);
    this.setHidden(this.subheading, state.hideSubheading);
    this.items.finishedLast = state.finishedLast;
    this.items.show(state.items);
    fit(this.title.box, this.subheading.box);
    const box = cursor && this.allBoxes()[cursor.box];
    if (box && !box.hidden) {
      box.focus();
      box.setSelectionRange(cursor.start, cursor.end);
    }
    this.run += 1;
    this.message("undo", "");
    this.refresh();
    this.save();
  }

  private allBoxes(): HTMLTextAreaElement[] {
    return [...this.root.querySelectorAll<HTMLTextAreaElement>(".body textarea")];
  }

  private cursor(): Cursor | null {
    const at = document.activeElement;
    if (!(at instanceof HTMLTextAreaElement)) return null;
    const box = this.allBoxes().indexOf(at);
    return box < 0 ? null : { box, start: at.selectionStart, end: at.selectionEnd };
  }

  /** Makes the buttons and switches match the note. */
  private refresh(): void {
    this.undoButton.hidden = !this.history.canUndo;
    this.redoButton.hidden = !this.history.canRedo;
    this.finished.hidden = !this.items.hasFinished();
    this.panel?.querySelectorAll<HTMLInputElement>(".headings input").forEach((tick, i) => {
      tick.checked = ![this.title, this.subheading][i]!.box.hidden;
    });
    const last = this.panel?.querySelector<HTMLInputElement>(".finished-last input");
    if (last) last.checked = this.items.finishedLast;
    this.showLabel();
  }

  /** Up on the first line of an item goes to the one above, and Down on the last line below. */
  private onArrow(e: KeyboardEvent): void {
    const up = e.key === "ArrowUp";
    if ((!up && e.key !== "ArrowDown") || e.isComposing) return;
    if (e.shiftKey || e.altKey || e.ctrlKey || e.metaKey) return;
    const box = e.target as HTMLTextAreaElement;
    const boxes = this.textBoxes();
    const other = boxes[boxes.indexOf(box) + (up ? -1 : 1)];
    if (!other || !boxes.includes(box)) return;
    const index = up ? box.selectionStart : box.selectionEnd;
    const caret = caretOf(box, index, this.pressedEnd);
    const go = (x: number) => {
      this.column ??= x;
      const to = indexAt(other, up ? "last" : "first", this.column);
      other.focus();
      other.setSelectionRange(to, to);
    };
    this.pressedEnd = false;
    if (caret.wrap === undefined) {
      if (!(up ? caret.first : caret.last)) return;
      e.preventDefault();
      return go(caret.x);
    }
    // Where a line wraps, its end and the start of the next line are the same place in the
    // text, and only the browser knows which it is. If it can't move, this was the edge.
    const x = up ? caret.wrap : caret.x;
    setTimeout(() => {
      const still = document.activeElement === box && box.selectionStart === index && box.selectionEnd === index;
      if (still) go(x);
    });
  }

  /** The title, or whatever comes first when it is hidden. */
  focusFirst(): void {
    this.textBoxes()[0]?.focus();
  }

  private textBoxes(): HTMLTextAreaElement[] {
    return [...this.root.querySelectorAll<HTMLTextAreaElement>(".body textarea:not([hidden])")];
  }

  isBlank(): boolean {
    const { title, subheading, items } = this.read();
    return !title && !subheading && items.every((item) => !item.text);
  }

  /** Sends any waiting change straight away. */
  async flush(): Promise<void> {
    if (this.saveTimer === undefined) return;
    clearTimeout(this.saveTimer);
    this.saveTimer = undefined;
    await this.send();
  }

  private send(): Promise<void> {
    return this.actions.save(this.read(), this.settled.splice(0));
  }

  /** Does what "Find or add" or a phone asks, as a step that can be undone here. Gives a problem or null. */
  apply(change: Change): Problem | null {
    if (this.blocked || this.isDeleted()) return "note-gone";
    const id = change.do === "tick" ? undefined : change.id;
    if (id && this.asked.has(id)) return null;
    if (this.isBusy()) return "busy";
    this.before = this.cursor();
    const problem = this.make(change);
    if (id && !problem) {
      this.asked.add(id);
      this.settled.push(id);
    }
    return problem;
  }

  private make(change: Change): Problem | null {
    if (change.do === "add") return this.items.put(change.text) ? null : "full";
    if (change.do === "delete") return this.items.drop(change, change.done) ? null : "item-gone";
    return this.items.tick(change, change.done) ? null : "item-gone";
  }

  /** Draws attention to this note, and to one item when there is one. */
  point(item: At | null): void {
    if (this.panel) this.togglePanel();
    this.closeDates(false);
    if (item) this.items.point(item);
    else this.focusFirst();
    this.root.classList.remove("found");
    // Starts it again when it was still going.
    void this.root.offsetWidth;
    this.root.classList.add("found");
    clearTimeout(this.foundTimer);
    this.foundTimer = window.setTimeout(() => this.root.classList.remove("found"), FOUND_SECONDS * 1000);
  }

  showSaved(ok: boolean): void {
    this.notSaved = !ok;
    this.showLabel();
    this.message("save-error", ok ? "" : "Your changes could not be saved. Trying again.");
  }

  /** The note was brought back while its window was still open. */
  restored(): void {
    clearTimeout(this.closeTimer);
    this.root.classList.remove("deleted");
    this.root.querySelector(".undo")?.remove();
    this.fitAll();
  }

  private bar(...buttons: Node[]): HTMLElement {
    return el(
      "header",
      {
        class: "bar",
        mousedown: (e: MouseEvent) => {
          if (e.button !== 0 || this.locked || (e.target as Element).closest("button:not(.mover)")) return;
          e.preventDefault();
          this.actions.drag();
        },
      },
      el("button", {
        type: "button",
        class: "mover",
        "aria-label": "Move note. Arrow keys move it, Shift and arrow keys resize it.",
        keydown: (e: KeyboardEvent) => this.onMoverKey(e),
      }),
      ...buttons,
    );
  }

  private onMoverKey(e: KeyboardEvent): void {
    const step = { ArrowLeft: [-10, 0], ArrowRight: [10, 0], ArrowUp: [0, -10], ArrowDown: [0, 10] }[e.key];
    if (!step || this.locked) return;
    e.preventDefault();
    const [x, y] = step as [number, number];
    if (e.shiftKey) this.actions.nudge(0, 0, x, y);
    else this.actions.nudge(x, y, 0, 0);
  }

  private heading(label: string, value: string): Heading {
    const name = label.toLowerCase();
    const box = el("textarea", {
      class: name,
      rows: "1",
      placeholder: label,
      "aria-label": label,
      spellcheck: "false",
      maxlength: String(MAX_TEXT),
      input: () => {
        // A pasted line break would look like a second heading.
        if (/[\r\n]/.test(box.value)) box.value = box.value.replace(/[\r\n]+/g, " ");
        fit(box);
        this.changed({ typing: true });
      },
      keydown: (e: KeyboardEvent) => {
        if (e.key !== "Enter" || e.isComposing) return;
        e.preventDefault();
        const boxes = this.textBoxes();
        boxes[boxes.indexOf(box) + 1]?.focus();
      },
    });
    box.value = value;
    const hide = el(
      "button",
      {
        type: "button",
        class: "hide",
        title: `Hide ${name}. Your text is kept.`,
        "aria-label": `Hide ${name}`,
        click: () => {
          const boxes = this.textBoxes();
          const next = boxes[boxes.indexOf(box) + 1];
          this.toggleHeading(heading, true);
          next?.focus();
        },
      },
      icon("hide"),
    );
    const show = el(
      "button",
      {
        type: "button",
        title: `Show the ${name} again`,
        "aria-label": `Show ${name}`,
        click: () => {
          this.toggleHeading(heading, false);
          box.focus();
        },
      },
      icon("plus"),
      label,
    );
    const heading: Heading = { box, show, row: el("div", { class: `heading for-${name}` }, box, hide) };
    return heading;
  }

  private setHidden({ box, row, show }: Heading, hidden: boolean): void {
    box.hidden = row.hidden = hidden;
    show.hidden = !hidden;
  }

  /** The items are below the headings, so hiding both puts the first item at the very top. */
  private toggleHeading(heading: Heading, hidden: boolean): void {
    this.setHidden(heading, hidden);
    // Its height could not be measured while it was hidden.
    this.fitAll();
    this.changed();
  }

  private headingSwitch(name: string, heading: Heading): HTMLElement {
    const tick = el("input", { type: "checkbox", change: () => this.toggleHeading(heading, !tick.checked) });
    tick.checked = !heading.box.hidden;
    return el("label", {}, tick, name);
  }

  private finishedSwitch(): HTMLElement {
    const tick = el("input", {
      type: "checkbox",
      change: () => {
        this.items.finishedLast = tick.checked;
        if (tick.checked) this.items.sort();
        else this.items.stopMoving();
        this.changed();
      },
    });
    tick.checked = this.items.finishedLast;
    return el("label", { class: "finished-last" }, tick, "Move finished items to the bottom");
  }

  /** Something that Undo can take back. Gives the step it is part of. */
  private changed(how: { typing?: boolean; with?: unknown } = {}): unknown {
    // The first letters of a word that is still being chosen are saved, but are not a step.
    if (!this.composing) {
      const after = this.cursor();
      let group: string | undefined;
      if (how.typing) {
        if (!sameCursor(this.before, this.runEnd)) this.run += 1;
        const longer = after && this.before && after.start < this.before.start ? "less" : "more";
        group = `${this.run} ${after?.box} ${longer}`;
      }
      this.history.record(this.undoable(this.history.state), this.before, after, { group, with: how.with });
      this.before = this.runEnd = after;
      this.refresh();
    }
    this.save();
    return this.history.last;
  }

  private save(): void {
    clearTimeout(this.saveTimer);
    this.saveTimer = window.setTimeout(() => void this.flush(), SAVE_DELAY);
  }

  private showLock(): void {
    const name = this.locked ? "Unlock position and size" : "Lock position and size";
    this.lock.replaceChildren(icon(this.locked ? "locked" : "unlocked"));
    this.lock.title = name;
    this.lock.setAttribute("aria-label", name);
    this.lock.setAttribute("aria-pressed", String(this.locked));
    this.root.classList.toggle("locked", this.locked);
  }

  private applyStyle(): void {
    const { background, font, fontSize } = this.style;
    const ink = inkFor(background);
    const { solid } = this.style;
    const soft = softShare(background, solid);
    const page = document.documentElement;
    const set = (name: string, value: string) => page.style.setProperty(name, value);
    page.classList.toggle("faded", solid < 100);
    set("--solid", `${solid}%`);
    set("--soft-share", `${soft}%`);
    set("--paper", background);
    set("--ink", ink);
    set("--font", `${JSON.stringify(font)}, system-ui, sans-serif`);
    set("--size", `${fontSize}px`);
    set("color-scheme", ink.startsWith("#f") ? "dark" : "light");
    // A font loads after it is first used, and text can then take up more lines.
    requestAnimationFrame(() => this.fitAll());
    void document.fonts?.load(`${fontSize}px ${JSON.stringify(font)}`).then(() => this.fitAll());
  }

  private togglePanel(): void {
    const open = !this.panel;
    this.styleButton.setAttribute("aria-expanded", String(open));
    if (this.panel) {
      this.panel.remove();
      this.panel = undefined;
      this.styleButton.focus();
      return;
    }
    this.panel = stylePanel(
      this.style,
      (style) => {
        // Only when it starts or stops. In between, the page alone fades the paper.
        const turned = (style.solid < 100) !== (this.style.solid < 100);
        this.style = style;
        if (turned) this.actions.seeThrough(style);
        this.applyStyle();
        this.save();
      },
      () => this.actions.fonts(),
      () => this.togglePanel(),
      [this.headingSwitch("Title", this.title), this.headingSwitch("Subheading", this.subheading)],
      this.finishedSwitch(),
      [this.panelButton("Copy as text", () => void this.copy()), this.panelButton("All settings", () => this.actions.settings())],
    );
    this.root.append(this.panel);
    this.panel.querySelector<HTMLElement>(".headings input")?.focus();
  }

  private panelButton(name: string, click: () => void): HTMLElement {
    const go = () => {
      this.togglePanel();
      click();
    };
    return el("button", { type: "button", class: "word", click: go }, name);
  }

  /** The whole note as plain text. Ctrl+C still copies only what is selected. */
  private async copy(): Promise<void> {
    if (this.blocked || this.isDeleted()) return;
    let said = "Copied";
    try {
      await this.actions.copy(plainText(this.read()));
    } catch {
      said = "The note could not be copied. Try again.";
    }
    clearTimeout(this.copiedTimer);
    this.message("copied", said);
    this.copiedTimer = window.setTimeout(() => this.message("copied", ""), COPIED_SECONDS * 1000);
  }

  private openDates(row: HTMLElement, now: string | undefined, set: (due?: string) => void): void {
    const again = this.dates?.row === row;
    this.closeDates(true);
    // The label also closes what it opened.
    if (again) return;
    const text = row.querySelector("textarea")!;
    const choice = dateChoice(now, (day) => {
      this.closeDates(true);
      // Undo puts the cursor back in this item.
      this.before = this.cursor();
      set(day);
    }, () => this.placeDates());
    choice.addEventListener("keydown", (e) => {
      if (e.key !== "Escape") return;
      e.stopPropagation();
      this.closeDates(true);
    });
    this.dates = { choice, row, cursor: [text.selectionStart, text.selectionEnd] };
    row.classList.add("dating");
    this.root.append(choice);
    this.placeDates();
    choice.querySelector("button")!.focus();
  }

  /** Below the item, or above it when there is no room, and never outside the note. */
  private placeDates(): void {
    if (!this.dates) return;
    const { choice, row } = this.dates;
    const [note, item] = [this.root.getBoundingClientRect(), row.getBoundingClientRect()];
    const [top, bottom] = [item.top - note.top, item.bottom - note.top];
    const [tall, most] = [choice.offsetHeight, note.height - EDGE];
    const best = bottom + tall <= most || top - tall < BAR ? bottom : top - tall;
    choice.style.top = `${Math.max(BAR, Math.min(best, most - tall))}px`;
  }

  /** `back` puts the cursor in the item again, where it was. */
  private closeDates(back: boolean): void {
    if (!this.dates) return;
    const { choice, row, cursor } = this.dates;
    this.dates = undefined;
    row.classList.remove("dating");
    choice.remove();
    if (!back || !row.isConnected) return;
    const text = row.querySelector("textarea")!;
    text.focus();
    text.setSelectionRange(...cursor);
  }

  private async delete(): Promise<void> {
    this.closeDates(false);
    // The newest typing must be in the note that can be brought back.
    clearTimeout(this.saveTimer);
    this.saveTimer = undefined;
    await this.send();
    if (!(await this.actions.delete())) return;
    if (this.panel) this.togglePanel();
    if (this.isBlank()) return this.actions.close();
    const undo = el(
      "button",
      {
        type: "button",
        click: async () => {
          if (await this.actions.undoDelete()) this.restored();
        },
      },
      "Undo",
    );
    const close = el(
      "button",
      {
        type: "button",
        class: "close",
        title: "Close now",
        "aria-label": "Close now",
        click: (e: MouseEvent) => {
          // It is where the bin was, so a double click on the bin must not take Undo away.
          if (e.detail > 1) return;
          clearTimeout(this.closeTimer);
          this.actions.close();
        },
      },
      icon("close"),
    );
    this.root.classList.add("deleted");
    this.root.append(el("div", { class: "undo", role: "status" }, el("p", {}, "Note deleted"), undo, close));
    undo.focus();
    this.closeTimer = window.setTimeout(() => this.actions.close(), UNDO_NOTE_SECONDS * 1000);
  }

  /** Undo right next to what happened, for as long as it is likely to be noticed. */
  private offerUndo(message: string, putBack: () => void): void {
    const step = this.history.last;
    const undo = el(
      "button",
      {
        type: "button",
        class: "word",
        click: () => {
          this.message("undo", "");
          // Something else may have changed since. That must stay.
          if (this.history.last === step) this.undo();
          else putBack();
        },
      },
      "Undo",
    );
    this.message("undo", message, undo);
    this.undoTimer = window.setTimeout(() => this.message("undo", ""), UNDO_SECONDS * 1000);
  }

  private say(kind: MessageKind, message: string): void {
    const close = () => this.message(kind, "");
    this.message(
      kind,
      message,
      el("button", { type: "button", title: "Dismiss", "aria-label": "Dismiss", click: close }, icon("close")),
    );
  }

  /** Shows a message in place of the last one of its kind. Without text it only goes away. */
  private message(kind: MessageKind, text: string, ...buttons: Node[]): void {
    if (kind === "undo") clearTimeout(this.undoTimer);
    this.messages.querySelector(`[data-kind="${kind}"]`)?.remove();
    if (text) this.messages.append(el("p", { class: "status", "data-kind": kind }, text, ...buttons));
  }
}

function sameCursor(a: Cursor | null, b: Cursor | null): boolean {
  return a !== null && b !== null && a.box === b.box && a.start === b.start && a.end === b.end;
}

function sameNote(a: Undoable, b: Undoable): boolean {
  return (
    a.title === b.title &&
    a.subheading === b.subheading &&
    a.hideTitle === b.hideTitle &&
    a.hideSubheading === b.hideSubheading &&
    a.finishedLast === b.finishedLast &&
    a.items.length === b.items.length &&
    a.items.every((item, i) => sameItem(item, b.items[i]!))
  );
}
