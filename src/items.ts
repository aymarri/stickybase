import { COMMAND, letterOf } from "./browser-keys";
import { isOn } from "./caret";
import { labelOf, today } from "./dates";
import { el, fit, icon } from "./dom";
import { linksIn } from "./links";
import { MAX_ITEMS, MAX_TEXT, type At, type Item, type Kind } from "./model";

/** What the list needs from the note around it. */
export interface Host {
  /**
   * Something changed. Typing in one place becomes one step to undo. `with` makes this part
   * of an earlier step, if nothing else happened since. Gives the step that it became.
   */
  changed(how?: { typing?: boolean; with?: unknown }): unknown;
  /** One item is about to be removed. Undo puts the cursor at the end of it. */
  willRemove(box: HTMLTextAreaElement): void;
  /** Shows a message that has an Undo button for a while. */
  removed(message: string, putBack: () => void): void;
  say(message: string): void;
  openLink(address: string): void;
  /** Asks for a day. Calls `set` with the answer, or without one when the date has to go. */
  chooseDate(row: HTMLElement, now: string | undefined, set: (due?: string) => void): void;
}

/** A tick by mistake is easy to take back while the item is still in the same place. */
const MOVE_AFTER = 700;
const FULL = `This note is full. It holds ${MAX_ITEMS.toLocaleString("en")} items.`;
const TOO_LONG = "That was too long for one item, so the end was left out.";

/**
 * The list of tickboxes and text lines.
 * The page itself holds the current state, and `read` turns it back into data.
 */
export class ItemList {
  readonly root = el("ul", { class: "items" });
  /** Finished items move to the bottom of their part of the list. */
  finishedLast = false;
  private dragging = false;
  /** Items that were just ticked or unticked, and the step to undo that each one belongs to. */
  private readonly moving = new Map<HTMLElement, { step: unknown; timer?: number }>();

  constructor(items: Item[], private readonly host: Host) {
    this.root.append(...items.map((item) => this.row(item)));
    this.root.addEventListener("focusout", () => this.waitToMove());
  }

  /** Items that are still the same as in `before` are the same objects, to save memory. */
  read(before: Item[] = []): Item[] {
    const rows = this.rows();
    const added = rows.length - before.length;
    return rows.map((row, i) => {
      const item = itemOf(row);
      return [before[i], before[i - added]].find((old) => old && sameItem(old, item)) ?? item;
    });
  }

  /** Changes the list to these items, and leaves the ones that are the same alone. */
  show(items: Item[]): void {
    this.stopMoving();
    const rows = this.rows();
    const same = (row: number, item: number) => sameItem(itemOf(rows[row]!), items[item]!);
    let start = 0;
    while (start < rows.length && start < items.length && same(start, start)) start++;
    let end = 0;
    while (end < rows.length - start && end < items.length - start && same(rows.length - 1 - end, items.length - 1 - end))
      end++;
    const old = rows.slice(start, rows.length - end);
    const fresh = items.slice(start, items.length - end).map((item) => this.row(item));
    // Before the old ones go, so that the page does not jump.
    if (old[0]) old[0].before(...fresh);
    else if (rows[start]) rows[start]!.before(...fresh);
    else this.root.append(...fresh);
    old.forEach((row) => row.remove());
    fitRows(...fresh);
    (fresh[0] ?? this.rows()[start] ?? this.root.lastElementChild)?.scrollIntoView({ block: "nearest" });
  }

  add(kind: Kind): void {
    if (!this.hasRoom()) return;
    const row = this.row({ kind, text: "", done: false });
    this.root.insertBefore(row, this.end(kind));
    this.host.changed();
    focus(row);
    row.scrollIntoView({ block: "nearest" });
  }

  /** Adds an item from another window, so the keyboard stays where it is. False when it is full. */
  put(text: string): boolean {
    const before = this.end("tick");
    const last = before ? before.previousElementSibling : this.root.lastElementChild;
    if (last && tickOf(last) && !isDone(last) && !textOf(last).value && !dueOf(last)) {
      // A new note starts with an empty item. That is where someone would write this.
      textOf(last).value = text;
      fitRows(last as HTMLElement);
      this.showLink(last as HTMLElement);
    } else {
      if (this.root.children.length >= MAX_ITEMS) return false;
      const row = this.row({ kind: "tick", text, done: false });
      this.root.insertBefore(row, before);
      fitRows(row);
    }
    this.host.changed();
    return true;
  }

  /** Ticks or unticks an item from another window. False when it is no longer there. */
  tick(at: At, done: boolean): boolean {
    // A ticked item moves away by itself here, and can end up where its twin was.
    const row = this.find(at, (row) => !this.finishedLast || isDone(row) !== done);
    const tick = row && tickOf(row);
    if (!tick) return false;
    if (tick.checked !== done) {
      tick.checked = done;
      this.ticked(row);
    }
    return true;
  }

  /** Deletes an item from another window, which can be undone here. False when it is not there. */
  drop(at: At, done: boolean): boolean {
    const row = this.find(at, (row) => isDone(row) === done);
    if (!row) return false;
    this.takeOut([row], "Item deleted from your phone", row.contains(document.activeElement));
    return true;
  }

  /** Puts the keyboard in an item, and that in the middle of the note. */
  point(at: At): void {
    const row = this.find(at);
    if (!row) return;
    focus(row);
    row.scrollIntoView({ block: "center" });
  }

  /** The item that was at this place, or the nearest one with the same text. */
  private find({ index, text }: At, first: (row: HTMLElement) => boolean = () => true): HTMLElement | undefined {
    const rows = this.rows().map((row, i) => ({ row, away: Math.abs(i - index), late: +!first(row) }));
    const same = rows.filter(({ row }) => textOf(row).value === text);
    return same.sort((a, b) => a.late - b.late || a.away - b.away)[0]?.row;
  }

  /** New items go before this row, which is not below the finished ones when those are last. */
  private end(kind: Kind): HTMLElement | null {
    let before: HTMLElement | null = null;
    if (this.finishedLast && kind === "tick")
      for (const other of this.rows().reverse()) {
        if (!isDone(other)) break;
        before = other;
      }
    return before;
  }

  private ticked(row: HTMLElement): void {
    this.showDue(row);
    const step = this.host.changed();
    if (this.finishedLast) this.moveSoon(row, step);
  }

  fitAll(): void {
    fitRows(...this.rows());
  }

  /** It has become another day. This changes no item, so there is nothing to save or undo. */
  newDay(): void {
    const dated = this.rows().filter(dueOf);
    // First all the labels and then all the heights, so that a long note stays quick.
    fitRows(...dated.filter((row) => this.showLabel(row)));
  }

  hasFinished(): boolean {
    return this.root.querySelector("input:checked") !== null;
  }

  clearFinished(): void {
    const rows = this.rows().filter(isDone);
    const many = rows.length > 1 ? `${rows.length} finished items cleared` : "Finished item cleared";
    this.takeOut(rows, many);
  }

  untickAll(): void {
    this.stopMoving();
    for (const row of this.rows().filter(isDone)) {
      tickOf(row)!.checked = false;
      this.showDue(row);
    }
    this.host.changed();
  }

  /** Puts finished items below the others in each part of the list, in the same order. */
  sort(): void {
    this.stopMoving();
    const sorted: HTMLElement[] = [];
    for (let rows = this.rows(); rows.length; ) {
      const end = rows.findIndex((row) => !tickOf(row));
      const part = rows.splice(0, end < 0 ? rows.length : end);
      sorted.push(...part.filter((row) => !isDone(row)), ...part.filter(isDone), ...rows.splice(0, 1));
    }
    if (sorted.some((row, i) => this.root.children[i] !== row)) this.glide(() => this.root.append(...sorted));
  }

  /** Nothing moves by itself any more. For when the list is replaced or closed. */
  stopMoving(): void {
    this.moving.forEach(({ timer }) => clearTimeout(timer));
    this.moving.clear();
  }

  get isDragging(): boolean {
    return this.dragging;
  }

  private rows(): HTMLElement[] {
    return [...this.root.children] as HTMLElement[];
  }

  private hasRoom(): boolean {
    if (this.root.children.length < MAX_ITEMS) return true;
    this.host.say(FULL);
    return false;
  }

  private row(item: Item): HTMLLIElement {
    const tick = item.kind === "tick";
    const text = el("textarea", {
      rows: "1",
      maxlength: String(MAX_TEXT),
      "aria-label": tick ? "Item" : "Text",
      placeholder: tick ? "To do" : "Text",
      spellcheck: "false",
      input: () => {
        fitRows(row);
        this.showLink(row);
        this.host.changed({ typing: true });
      },
      keydown: (e: KeyboardEvent) => this.onKey(e, row),
      paste: (e: ClipboardEvent) => this.onPaste(e, row),
      click: (e: MouseEvent) => {
        if (!e.ctrlKey && !e.metaKey) return;
        const link = linksIn(text.value).find((l) => isOn(text, l.start, l.end, e.clientX, e.clientY));
        if (link) this.host.openLink(link.address);
      },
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
      const box = el("input", {
        type: "checkbox",
        "aria-label": "Done",
        change: () => this.ticked(row),
      });
      box.checked = item.done;
      row.append(box);
    }
    row.append(text);
    if (tick) {
      row.append(el("button", { type: "button", class: "due", tabindex: "-1", click: () => this.askDate(row) }));
      setDue(row, item.due);
      this.showLabel(row);
    }
    row.append(remove);
    this.showLink(row);
    return row;
  }

  private askDate(row: HTMLElement): void {
    this.host.chooseDate(row, dueOf(row), (due) => {
      if (!row.isConnected || due === dueOf(row)) return;
      setDue(row, due);
      this.showDue(row);
      this.host.changed();
    });
  }

  private showDue(row: HTMLElement): void {
    // The label takes room, so the text can need more lines.
    if (this.showLabel(row)) fitRows(row);
  }

  /** The label of an item, or the button that adds one. Returns true when it looks different. */
  private showLabel(row: HTMLElement): boolean {
    const button = row.querySelector<HTMLButtonElement>(".due");
    if (!button) return false;
    const due = dueOf(row);
    const label = due && labelOf(due, isDone(row), today());
    const shows = label ? `${label.full}, ${label.text}` : "nothing";
    if (button.dataset.shows === shows) return false;
    button.dataset.shows = shows;
    button.classList.toggle("none", !label);
    button.classList.toggle("late", Boolean(label && label.late));
    button.classList.toggle("today", label ? label.text === "Today" : false);
    button.title = `${label ? `${label.full}.\nClick to change it` : "Add a date"} (${COMMAND}+D)`;
    button.setAttribute("aria-label", label ? label.full : "Add a date");
    button.replaceChildren(label ? label.text : icon("calendar"));
    // People who can't see the label hear it when they are in the text.
    if (label) textOf(row).setAttribute("aria-description", label.full);
    else textOf(row).removeAttribute("aria-description");
    return true;
  }

  /** A text box can't hold a link, so an item with a web address gets a button for it. */
  private showLink(row: HTMLElement): void {
    const links = linksIn(textOf(row).value);
    const old = row.querySelector<HTMLButtonElement>(".link");
    const address = links[0]?.address;
    if (old?.dataset.address === address && old?.dataset.many === String(links.length > 1)) return;
    old?.remove();
    if (!address) return;
    const more = links.length > 1 ? `\nHold ${COMMAND} and click an address to open that one.` : "";
    const button = el(
      "button",
      {
        type: "button",
        class: "link",
        title: `Open ${address}${more}`,
        "aria-label": `Open ${address}`,
        "data-address": address,
        "data-many": String(links.length > 1),
        click: () => this.host.openLink(address),
      },
      icon("link"),
    );
    row.querySelector(".remove")!.before(button);
  }

  private remove(row: HTMLElement): void {
    this.takeOut([row], textOf(row).value ? "Item deleted" : "");
  }

  /**
   * Removes rows, and offers to put them back when there is a message. `here` is false when
   * nobody did that on this note, so the keyboard has to stay where it is.
   */
  private takeOut(rows: HTMLElement[], message: string, here = true): void {
    const all = this.rows();
    const taken = rows.map((row) => ({ index: all.indexOf(row), item: itemOf(row) }));
    const gone = new Set(rows);
    const first = all.indexOf(rows[0]!);
    const next =
      all.slice(0, first).findLast((row) => !gone.has(row)) ?? all.slice(first).find((row) => !gone.has(row));
    if (rows.length === 1 && here) this.host.willRemove(textOf(rows[0]!));
    rows.forEach((row) => row.remove());
    this.host.changed();
    if (next && rows.length === 1 && here) focus(next);
    if (!message) return;
    this.host.removed(message, () => {
      for (const { index, item } of taken) {
        if (!this.hasRoom()) break;
        const row = this.row(item);
        this.root.insertBefore(row, this.root.children[index] ?? null);
        fitRows(row);
        if (taken.length === 1) focus(row);
      }
      this.host.changed();
    });
  }

  private onKey(e: KeyboardEvent, row: HTMLLIElement): void {
    // Enter also confirms a word in Japanese, Chinese and Korean typing.
    if (e.isComposing) return;
    const text = textOf(row);
    const kind: Kind = tickOf(row) ? "tick" : "text";
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      if (!this.hasRoom()) return;
      const rest = text.value.slice(text.selectionEnd);
      // The date stays with the upper part, unless all of the text goes down.
      const due = text.selectionStart === 0 && rest ? dueOf(row) : undefined;
      const next = this.row({ kind, text: rest, done: false, due });
      text.value = text.value.slice(0, text.selectionStart);
      row.after(next);
      if (due) setDue(row, undefined);
      this.showLabel(row);
      fitRows(row, next);
      this.showLink(row);
      focus(next, 0);
      this.host.changed();
    } else if (e.key === "Backspace" && text.value === "" && row.parentElement!.children.length > 1) {
      e.preventDefault();
      this.remove(row);
    } else if (e.key === "Backspace" && text.selectionEnd === 0 && !e.altKey && !e.metaKey) {
      this.join(e, row);
    } else if (letterOf(e) === "d" && (COMMAND === "Cmd" ? e.metaKey : e.ctrlKey) && !e.altKey && !e.shiftKey) {
      e.preventDefault();
      if (kind === "tick") this.askDate(row);
      else this.host.say("Only an item with a tickbox can have a date.");
    } else if (e.altKey && (e.key === "ArrowUp" || e.key === "ArrowDown")) {
      e.preventDefault();
      const other = e.key === "ArrowUp" ? row.previousElementSibling : row.nextElementSibling;
      if (!other) return;
      if (e.key === "ArrowUp") other.before(row);
      else other.after(row);
      text.focus();
      this.host.changed();
    }
  }

  /** Adds an item to the end of the one above, which keeps its own tick. */
  private join(e: KeyboardEvent, row: HTMLElement): void {
    const above = row.previousElementSibling as HTMLElement | null;
    if (!above) return;
    e.preventDefault();
    const [into, from] = [textOf(above), textOf(row)];
    const meet = into.value.length;
    if (meet === 0) {
      // There is nothing above to join to. Removing that empty item keeps this one's tick.
      above.remove();
      focus(row, 0);
    } else {
      if (meet + from.value.length > MAX_TEXT) return this.host.say("Together they are too long for one item.");
      into.value += from.value;
      if (tickOf(above)) setDue(above, dueOf(above) ?? dueOf(row));
      this.showLabel(above);
      row.remove();
      fitRows(above);
      this.showLink(above);
      focus(above, meet);
    }
    this.host.changed();
  }

  /** Pasting several lines makes several items. */
  private onPaste(e: ClipboardEvent, row: HTMLLIElement): void {
    const pasted = e.clipboardData?.getData("text/plain") ?? "";
    const text = textOf(row);
    let lines = pasted
      .split(/\r?\n/)
      .map((line) => line.trim())
      .filter(Boolean);
    if (lines.length < 2) {
      const left = text.value.length - (text.selectionEnd - text.selectionStart);
      if (left + pasted.length > MAX_TEXT) this.host.say(TOO_LONG);
      return;
    }
    e.preventDefault();
    const room = MAX_ITEMS - this.root.children.length + 1;
    const extra = lines.length - room;
    if (extra > 0) {
      lines = lines.slice(0, room);
      this.host.say(`${FULL} ${extra === 1 ? "One line was" : `${extra.toLocaleString("en")} lines were`} left out.`);
    }
    const kind: Kind = tickOf(row) ? "tick" : "text";
    const [before, after] = [text.value.slice(0, text.selectionStart), text.value.slice(text.selectionEnd)];
    lines[0] = before + lines[0]!;
    const end = lines.at(-1)!.length;
    lines[lines.length - 1] += after;
    if (lines.some((line) => line.length > MAX_TEXT)) {
      lines = lines.map((line) => line.slice(0, MAX_TEXT));
      this.host.say(TOO_LONG);
    }
    text.value = lines[0]!;
    this.showLink(row);
    const rows = lines.slice(1).map((line) => this.row({ kind, text: line, done: false }));
    row.after(...rows);
    fitRows(row, ...rows);
    focus(rows.at(-1) ?? row, end);
    this.host.changed();
  }

  /** Moves an item to where it belongs after a tick, once nobody is busy with it. */
  private moveSoon(row: HTMLElement, step: unknown): void {
    clearTimeout(this.moving.get(row)?.timer);
    this.moving.set(row, { step });
    this.waitToMove();
  }

  /** Starts the wait for items that are due to move and were held up. */
  private waitToMove(): void {
    for (const [row, entry] of this.moving) {
      clearTimeout(entry.timer);
      entry.timer = window.setTimeout(() => this.moveNow(row, entry.step), MOVE_AFTER);
    }
  }

  private moveNow(row: HTMLElement, step: unknown): void {
    // Either ends with a call to `waitToMove`.
    if (this.dragging || (document.hasFocus() && document.activeElement === textOf(row))) return;
    this.moving.delete(row);
    if (!row.isConnected || !this.finishedLast) return;
    const rows = this.rows();
    const at = rows.indexOf(row);
    // Text lines work like headings, so an item stays between the one above and the one below.
    const start = rows.slice(0, at).findLastIndex((other) => !tickOf(other)) + 1;
    const next = rows.findIndex((other, i) => i > at && !tickOf(other));
    const end = next < 0 ? rows.length : next;
    let to: number;
    if (isDone(row)) {
      if (rows.slice(at + 1, end).every(isDone)) return;
      to = end;
    } else {
      if (!rows.slice(start, at).some(isDone)) return;
      const last = rows.slice(start, end).findLastIndex((other) => other !== row && !isDone(other));
      to = start + last + 1;
    }
    this.glide(() => moveBefore(row, rows[to] ?? null));
    this.host.changed({ with: step });
  }

  /** Shows rows moving from their old place to the new one, unless the system asks for less motion. */
  private glide(move: () => void): void {
    const still = typeof matchMedia !== "function" || matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (still) return move();
    const rows = this.rows();
    const before = rows.map((row) => row.getBoundingClientRect().top);
    move();
    const moved = rows.map((row, i) => [row, before[i]! - row.getBoundingClientRect().top] as const);
    for (const [row, by] of moved)
      if (by) row.animate({ transform: [`translateY(${by}px)`, "none"] }, { duration: 180, easing: "ease-out" });
  }

  private startDrag(e: PointerEvent, row: HTMLLIElement): void {
    if (e.button !== 0) return;
    e.preventDefault();
    // The list keeps hold of the pointer and not the row, because the row itself may have to
    // move in the page, which would end the drag.
    this.root.setPointerCapture(e.pointerId);
    row.classList.add("dragging");
    this.root.classList.add("sorting");
    this.dragging = true;
    let moved = false;
    const move = (e: PointerEvent) => {
      // Above the page, for example over the bar, always means the very top of the list,
      // even when the list is scrolled down.
      const above = e.clientY < this.root.parentElement!.getBoundingClientRect().top;
      const before = this.rows().find((other) => {
        const box = other.getBoundingClientRect();
        return other !== row && (above || e.clientY < box.top + box.height / 2);
      });
      if (before === undefined ? this.root.lastElementChild === row : row.nextElementSibling === before) return;
      moveBefore(row, before ?? null);
      moved = true;
      row.scrollIntoView({ block: "nearest" });
    };
    const stop = () => {
      row.classList.remove("dragging");
      this.root.classList.remove("sorting");
      this.dragging = false;
      this.root.removeEventListener("pointermove", move);
      this.root.removeEventListener("lostpointercapture", stop);
      if (moved) {
        // It stays where it was dropped, also if it was ticked just before.
        clearTimeout(this.moving.get(row)?.timer);
        this.moving.delete(row);
        this.host.changed();
      }
      this.waitToMove();
    };
    this.root.addEventListener("pointermove", move);
    this.root.addEventListener("lostpointercapture", stop);
  }
}

/**
 * Moving a row in the page would take the keyboard from it. So its neighbours move instead,
 * unless one of those has the keyboard.
 */
function moveBefore(row: HTMLElement, before: HTMLElement | null): void {
  const up = before && row.compareDocumentPosition(before) & Node.DOCUMENT_POSITION_PRECEDING;
  const passed = up ? between(before, row) : between(row.nextElementSibling, before);
  if (passed.some((other) => other.contains(document.activeElement))) row.parentElement!.insertBefore(row, before);
  else if (up) row.after(...passed);
  else row.before(...passed);
}

/** From `first` up to but not including `end`. */
function between(first: Element | null, end: Element | null): Element[] {
  const found: Element[] = [];
  for (let at = first; at && at !== end; at = at.nextElementSibling) found.push(at);
  return found;
}

/**
 * Makes rows as tall as their text. A label that would make the text wrap goes below it, so
 * that a long item, or one on a narrow note, keeps the whole width.
 */
function fitRows(...rows: HTMLElement[]): void {
  const dated = rows.filter(dueOf);
  // All of them, because the date may just have been removed.
  rows.forEach((row) => row.classList.remove("under"));
  fit(...rows.map(textOf));
  if (!dated.length) return;
  const line = parseFloat(getComputedStyle(textOf(dated[0]!)).lineHeight);
  const long = dated.filter((row) => parseFloat(textOf(row).style.height) > line * 1.5);
  long.forEach((row) => row.classList.add("under"));
  fit(...long.map(textOf));
}

export function sameItem(a: Item, b: Item): boolean {
  return a === b || (a.text === b.text && a.done === b.done && a.kind === b.kind && a.due === b.due);
}

function itemOf(row: Element): Item {
  const tick = tickOf(row);
  const due = dueOf(row);
  const item: Item = { kind: tick ? "tick" : "text", text: textOf(row).value, done: tick?.checked ?? false };
  return due ? { ...item, due } : item;
}

function dueOf(row: Element): string | undefined {
  return (row as HTMLElement).dataset.due;
}

function setDue(row: HTMLElement, due: string | undefined): void {
  if (due) row.dataset.due = due;
  else delete row.dataset.due;
}

function tickOf(row: Element): HTMLInputElement | null {
  return row.querySelector("input");
}

function isDone(row: Element): boolean {
  return tickOf(row)?.checked ?? false;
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
