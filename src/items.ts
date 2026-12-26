import { el, fit, icon } from "./dom";
import type { Item, Kind } from "./model";

/**
 * The list of tickboxes and text lines.
 * The page itself holds the current state, and `read` turns it back into data.
 */
export class ItemList {
  readonly root = el("ul", { class: "items" });

  constructor(items: Item[], private readonly changed: () => void) {
    this.root.append(...items.map((item) => this.row(item)));
  }

  read(): Item[] {
    return [...this.root.children].map((row) => {
      const tick = row.querySelector<HTMLInputElement>("input");
      return {
        kind: tick ? "tick" : "text",
        text: textOf(row).value,
        done: tick?.checked ?? false,
      };
    });
  }

  add(kind: Kind): void {
    const row = this.row({ kind, text: "", done: false });
    this.root.append(row);
    this.changed();
    focus(row);
    row.scrollIntoView({ block: "nearest" });
  }

  fitAll(): void {
    this.root.querySelectorAll("textarea").forEach(fit);
  }

  private row(item: Item): HTMLLIElement {
    const tick = item.kind === "tick";
    const text = el("textarea", {
      rows: "1",
      "aria-label": tick ? "Item" : "Text",
      placeholder: tick ? "To do" : "Text",
      spellcheck: "false",
      input: () => {
        fit(text);
        this.changed();
      },
      keydown: (e: KeyboardEvent) => this.onKey(e, row),
      paste: (e: ClipboardEvent) => this.onPaste(e, row),
    });
    text.value = item.text;
    const grip = el(
      "button",
      {
        type: "button",
        class: "grip",
        tabindex: "-1",
        title: "Drag to reorder, or press Alt and an arrow key",
        "aria-label": "Reorder",
        pointerdown: (e: PointerEvent) => this.startDrag(e, row),
      },
      icon("grip"),
    );
    const remove = el(
      "button",
      {
        type: "button",
        class: "remove",
        title: "Delete item",
        "aria-label": "Delete item",
        click: () => this.remove(row),
      },
      icon("close"),
    );
    const row: HTMLLIElement = el("li", { class: `item ${item.kind}` }, grip);
    if (tick) {
      const box = el("input", { type: "checkbox", "aria-label": "Done", change: () => this.changed() });
      box.checked = item.done;
      row.append(box);
    }
    row.append(text, remove);
    return row;
  }

  private remove(row: Element): void {
    const next = row.previousElementSibling ?? row.nextElementSibling;
    row.remove();
    this.changed();
    if (next) focus(next);
  }

  private onKey(e: KeyboardEvent, row: HTMLLIElement): void {
    // Enter also confirms a word in Japanese, Chinese and Korean typing.
    if (e.isComposing) return;
    const text = textOf(row);
    const kind: Kind = row.classList.contains("tick") ? "tick" : "text";
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      const next = this.row({ kind, text: text.value.slice(text.selectionEnd), done: false });
      text.value = text.value.slice(0, text.selectionStart);
      row.after(next);
      fit(text);
      fit(textOf(next));
      focus(next, 0);
      this.changed();
    } else if (e.key === "Backspace" && text.value === "" && row.parentElement!.children.length > 1) {
      e.preventDefault();
      this.remove(row);
    } else if (e.altKey && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      const other = e.key === "ArrowUp" ? row.previousElementSibling : row.nextElementSibling;
      if (!other) return;
      if (e.key === "ArrowUp") other.before(row);
      else other.after(row);
      text.focus();
      this.changed();
    }
  }

  /** Pasting several lines makes several items. */
  private onPaste(e: ClipboardEvent, row: HTMLLIElement): void {
    const lines = (e.clipboardData?.getData("text/plain") ?? "")
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(Boolean);
    if (lines.length < 2) return;
    e.preventDefault();
    const text = textOf(row);
    const kind: Kind = row.classList.contains("tick") ? "tick" : "text";
    const rest = text.value.slice(text.selectionEnd);
    text.value = text.value.slice(0, text.selectionStart) + lines[0];
    const rows = lines.slice(1).map((line) => this.row({ kind, text: line, done: false }));
    row.after(...rows);
    const last = rows[rows.length - 1]!;
    const end = textOf(last).value.length;
    textOf(last).value += rest;
    this.fitAll();
    focus(last, end);
    this.changed();
  }

  private startDrag(e: PointerEvent, row: HTMLLIElement): void {
    if (e.button !== 0) return;
    e.preventDefault();
    const grip = e.currentTarget as HTMLElement;
    grip.setPointerCapture(e.pointerId);
    row.classList.add("dragging");
    this.root.classList.add("sorting");
    let moved = false;
    const move = (e: PointerEvent) => {
      // Above the page, for example over the bar, always means the very top of the list,
      // even when the list is scrolled down.
      const above = e.clientY < this.root.parentElement!.getBoundingClientRect().top;
      const before = [...this.root.children].find((other) => {
        const box = other.getBoundingClientRect();
        return other !== row && (above || e.clientY < box.top + box.height / 2);
      });
      if (before === undefined ? this.root.lastElementChild === row : row.nextElementSibling === before) return;
      // Moving the row in the page would end the pointer capture, so its neighbours move instead.
      if (before && row.compareDocumentPosition(before) & Node.DOCUMENT_POSITION_PRECEDING) {
        const passed = between(before, row);
        row.after(...passed);
      } else {
        const passed = between(row.nextElementSibling!, before ?? null);
        row.before(...passed);
      }
      moved = true;
      row.scrollIntoView({ block: "nearest" });
    };
    const stop = () => {
      row.classList.remove("dragging");
      this.root.classList.remove("sorting");
      grip.removeEventListener("pointermove", move);
      grip.removeEventListener("lostpointercapture", stop);
      if (moved) this.changed();
    };
    grip.addEventListener("pointermove", move);
    grip.addEventListener("lostpointercapture", stop);
  }
}

/** From `first` up to but not including `end`. */
function between(first: Element, end: Element | null): Element[] {
  const found: Element[] = [];
  for (let at: Element | null = first; at && at !== end; at = at.nextElementSibling) found.push(at);
  return found;
}

function textOf(row: Element): HTMLTextAreaElement {
  return row.querySelector("textarea")!;
}

function focus(row: Element, at?: number): void {
  const text = textOf(row);
  text.focus();
  const position = at ?? text.value.length;
  text.setSelectionRange(position, position);
}
