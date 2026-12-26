import { inkFor } from "./colour";
import { el, fit, icon } from "./dom";
import { ItemList } from "./items";
import type { Content, NoteView, Style } from "./model";
import { stylePanel } from "./style-panel";

/** What a note asks the app to do. */
export interface Actions {
  save(content: Content): Promise<void>;
  newNote(): void;
  delete(): Promise<boolean>;
  undoDelete(): Promise<boolean>;
  close(): void;
  fonts(): Promise<string[]>;
  drag(): void;
  resize(corner: string): void;
  /** Moves and grows the note, for the keyboard. */
  nudge(x: number, y: number, wider: number, taller: number): void;
  nextNote(): void;
  help(): void;
}

/** A line above the items that can be hidden. Its text is kept while it is hidden. */
interface Heading {
  box: HTMLTextAreaElement;
  row: HTMLElement;
  /** Shown only while the heading is hidden. */
  show: HTMLButtonElement;
}

const SAVE_DELAY = 250;
const UNDO_SECONDS = 10;

export class NoteEditor {
  private readonly title: Heading;
  private readonly subheading: Heading;
  private readonly items: ItemList;
  private readonly lock: HTMLButtonElement;
  private readonly styleButton: HTMLButtonElement;
  private readonly status = el("p", { class: "status", role: "status" });
  private style: Style;
  private locked: boolean;
  private panel?: HTMLElement;
  private saveTimer?: number;
  private closeTimer?: number;

  constructor(
    private readonly root: HTMLElement,
    view: NoteView,
    private readonly actions: Actions,
  ) {
    const { content } = view;
    this.style = content.style;
    this.locked = content.locked;
    if (view.blocked) {
      root.replaceChildren(this.bar(), el("p", { class: "blocked", role: "alert" }, view.notice ?? ""));
      this.lock = this.styleButton = el("button");
      this.title = this.subheading = this.heading("", "");
      this.items = new ItemList([], () => {});
      this.applyStyle();
      return;
    }

    this.title = this.heading("Title", content.title);
    this.subheading = this.heading("Subheading", content.subheading);
    this.setHidden(this.title, content.hideTitle);
    this.setHidden(this.subheading, content.hideSubheading);
    this.items = new ItemList(content.items, () => this.changed());
    const button = (name: string, picture: Parameters<typeof icon>[0], click: () => void) =>
      el("button", { type: "button", title: name, "aria-label": name, click }, icon(picture));
    this.styleButton = button("Look and layout", "style", () => this.togglePanel());
    this.styleButton.setAttribute("aria-expanded", "false");
    this.lock = button("", "unlocked", () => {
      this.locked = !this.locked;
      this.showLock();
      this.changed();
    });

    root.replaceChildren(
      this.bar(
        button("New note", "plus", () => actions.newNote()),
        this.styleButton,
        this.lock,
        button("Delete note", "bin", () => void this.delete()),
      ),
      el(
        "div",
        { class: "body" },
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
      ),
      this.status,
      el("div", {
        class: "corner",
        "aria-hidden": "true",
        mousedown: (e: MouseEvent) => {
          e.preventDefault();
          if (e.button === 0 && !this.locked) actions.resize("SouthEast");
        },
      }),
    );
    this.showLock();
    this.applyStyle();
    if (view.notice) this.say(view.notice);
  }

  /** Keys that work anywhere in the note. Returns true when it used the key. */
  onKey(e: KeyboardEvent): boolean {
    if (e.key === "F1") this.actions.help();
    else if (e.key === "Tab" && e.ctrlKey) this.actions.nextNote();
    else if (e.key.toLowerCase() === "n" && (e.ctrlKey || e.metaKey) && !e.shiftKey && !e.altKey)
      this.actions.newNote();
    else return false;
    return true;
  }

  read(): Content {
    return {
      title: this.title.box.value,
      subheading: this.subheading.box.value,
      hideTitle: Boolean(this.title.box.hidden),
      hideSubheading: Boolean(this.subheading.box.hidden),
      items: this.items.read(),
      style: this.style,
      locked: this.locked,
    };
  }

  fitAll(): void {
    [this.title.box, this.subheading.box].forEach(fit);
    this.items.fitAll();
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
  flush(): void {
    if (this.saveTimer === undefined) return;
    clearTimeout(this.saveTimer);
    this.saveTimer = undefined;
    void this.actions.save(this.read());
  }

  showSaved(ok: boolean): void {
    if (!ok) this.say("Your changes could not be saved. Trying again.", "save-error");
    else if (this.status.dataset.kind === "save-error") this.say("");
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
      input: () => {
        // A pasted line break would look like a second heading.
        if (/[\r\n]/.test(box.value)) box.value = box.value.replace(/[\r\n]+/g, " ");
        fit(box);
        this.changed();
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
    this.panel?.querySelectorAll<HTMLInputElement>(".headings input").forEach((tick, i) => {
      tick.checked = ![this.title, this.subheading][i]!.box.hidden;
    });
    // Its height could not be measured while it was hidden.
    this.fitAll();
    this.changed();
  }

  private headingSwitch(name: string, heading: Heading): HTMLElement {
    const tick = el("input", { type: "checkbox", change: () => this.toggleHeading(heading, !tick.checked) });
    tick.checked = !heading.box.hidden;
    return el("label", {}, tick, name);
  }

  private changed(): void {
    clearTimeout(this.saveTimer);
    this.saveTimer = window.setTimeout(() => this.flush(), SAVE_DELAY);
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
    const set = (name: string, value: string) => document.documentElement.style.setProperty(name, value);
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
        this.style = style;
        this.applyStyle();
        this.changed();
      },
      () => this.actions.fonts(),
      () => this.togglePanel(),
      [this.headingSwitch("Title", this.title), this.headingSwitch("Subheading", this.subheading)],
    );
    this.root.append(this.panel);
    this.panel.querySelector<HTMLElement>(".headings input")?.focus();
  }

  private async delete(): Promise<void> {
    // The newest typing must be in the note that can be brought back.
    clearTimeout(this.saveTimer);
    this.saveTimer = undefined;
    await this.actions.save(this.read());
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
    this.root.classList.add("deleted");
    this.root.append(el("div", { class: "undo", role: "status" }, el("p", {}, "Note deleted"), undo));
    undo.focus();
    this.closeTimer = window.setTimeout(() => this.actions.close(), UNDO_SECONDS * 1000);
  }

  private say(message: string, kind = "notice"): void {
    this.status.dataset.kind = kind;
    this.status.replaceChildren(message);
    if (message && kind === "notice") {
      this.status.append(
        el(
          "button",
          { type: "button", title: "Dismiss", "aria-label": "Dismiss", click: () => this.say("") },
          icon("close"),
        ),
      );
    }
  }
}
