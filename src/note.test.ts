// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { COLOURS, type Content, type NoteView } from "./model";
import { isBrowserKey } from "./browser-keys";
import { contrast, inkFor } from "./colour";
import { NoteEditor, type Actions } from "./note";

const content = (part: Partial<Content> = {}): Content => ({
  title: "Today",
  subheading: "Saturday errands",
  hideTitle: false,
  hideSubheading: false,
  items: [
    { kind: "tick", text: "Buy milk", done: true },
    { kind: "tick", text: "Call the bank", done: false },
    { kind: "text", text: "Ask about fees", done: false },
  ],
  style: { background: "#ffe27a", font: "Nunito", fontSize: 15 },
  locked: false,
  ...part,
});

let root: HTMLElement;
let actions: { [K in keyof Actions]: ReturnType<typeof vi.fn<Actions[K]>> };

function open(part: Partial<Content> = {}, view: Partial<NoteView> = {}): NoteEditor {
  return new NoteEditor(root, { content: content(part), notice: null, blocked: false, ...view }, actions);
}
const boxes = () => [...root.querySelectorAll<HTMLTextAreaElement>(".item textarea")];
const button = (name: string) => root.querySelector<HTMLButtonElement>(`[aria-label="${name}"]`)!;
const press = (on: Element, key: string, more: KeyboardEventInit = {}) =>
  on.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }));
const saved = () => actions.save.mock.lastCall![0];

beforeEach(() => {
  vi.useFakeTimers();
  document.body.innerHTML = "<main></main>";
  root = document.querySelector("main")!;
  Element.prototype.scrollIntoView = vi.fn();
  actions = {
    save: vi.fn<Actions["save"]>().mockResolvedValue(),
    newNote: vi.fn(),
    delete: vi.fn<Actions["delete"]>().mockResolvedValue(true),
    undoDelete: vi.fn<Actions["undoDelete"]>().mockResolvedValue(true),
    close: vi.fn(),
    fonts: vi.fn<Actions["fonts"]>().mockResolvedValue(["Arial", "Nunito"]),
    drag: vi.fn(),
    resize: vi.fn(),
    nudge: vi.fn(),
    nextNote: vi.fn(),
    help: vi.fn(),
  };
});

describe("editing", () => {
  it("shows a note and reads back exactly the same thing", () => {
    expect(open().read()).toEqual(content());
  });

  it("treats note text as text, not as HTML", () => {
    const evil = "<img src=x onerror=alert(1)>";
    open({ title: evil, items: [{ kind: "text", text: evil, done: false }] });
    expect(root.querySelector("img")).toBeNull();
    expect(boxes()[0]!.value).toBe(evil);
  });

  it("saves once, shortly after the last change", () => {
    open();
    for (const text of ["B", "Bu", "Buy"]) {
      boxes()[1]!.value = text;
      boxes()[1]!.dispatchEvent(new Event("input"));
    }
    expect(actions.save).not.toHaveBeenCalled();
    vi.runAllTimers();
    expect(actions.save).toHaveBeenCalledTimes(1);
    expect(saved().items[1]!.text).toBe("Buy");
  });

  it("saves a tick, also when the note is locked", () => {
    open({ locked: true });
    root.querySelectorAll<HTMLInputElement>("input[type=checkbox]")[1]!.click();
    vi.runAllTimers();
    expect(saved().items[1]!.done).toBe(true);
  });

  it("Enter splits an item in two and keeps the kind", () => {
    const editor = open();
    boxes()[1]!.setSelectionRange(4, 5);
    press(boxes()[1]!, "Enter");
    expect(editor.read().items.map((i) => i.text)).toEqual(["Buy milk", "Call", "the bank", "Ask about fees"]);
    expect(document.activeElement).toBe(boxes()[2]);
  });

  it("Enter does nothing while a word is being composed", () => {
    const editor = open();
    press(boxes()[1]!, "Enter", { isComposing: true });
    expect(editor.read().items).toHaveLength(3);
  });

  it("Backspace removes an empty item but never the last one", () => {
    const editor = open({ items: [{ kind: "tick", text: "", done: false }, { kind: "tick", text: "", done: false }] });
    press(boxes()[1]!, "Backspace");
    expect(editor.read().items).toHaveLength(1);
    press(boxes()[0]!, "Backspace");
    expect(editor.read().items).toHaveLength(1);
  });

  it("Alt and an arrow key move an item", () => {
    const editor = open();
    press(boxes()[0]!, "ArrowDown", { altKey: true });
    expect(editor.read().items.map((i) => i.text)).toEqual(["Call the bank", "Buy milk", "Ask about fees"]);
    press(boxes()[0]!, "ArrowUp", { altKey: true });
    expect(editor.read().items[0]!.text).toBe("Call the bank");
  });

  it("pasting several lines makes several items", () => {
    const editor = open({ items: [{ kind: "tick", text: "ab", done: false }] });
    boxes()[0]!.setSelectionRange(1, 1);
    const paste = new Event("paste", { bubbles: true, cancelable: true });
    Object.assign(paste, { clipboardData: { getData: () => "one\r\n\r\n two \nthree" } });
    boxes()[0]!.dispatchEvent(paste);
    expect(editor.read().items.map((i) => i.text)).toEqual(["aone", "two", "threeb"]);
  });
});

describe("position and size", () => {
  const down = (on: Element) => on.dispatchEvent(new MouseEvent("mousedown", { button: 0, bubbles: true, cancelable: true }));

  it("the bar moves the note and the corner resizes it", () => {
    open();
    down(root.querySelector(".bar")!);
    down(root.querySelector(".corner")!);
    expect(actions.drag).toHaveBeenCalledTimes(1);
    expect(actions.resize).toHaveBeenCalledWith("SouthEast");
  });

  it("neither works when locked", () => {
    const editor = open();
    button("Lock position and size").click();
    down(root.querySelector(".bar")!);
    down(root.querySelector(".corner")!);
    expect(actions.drag).not.toHaveBeenCalled();
    expect(actions.resize).not.toHaveBeenCalled();
    expect(editor.read().locked).toBe(true);
  });
});

describe("hiding the headings", () => {
  const box = (name: string) => root.querySelector<HTMLTextAreaElement>(`.${name}`)!;
  const toggle = (name: string) => {
    const label = [...root.querySelectorAll(".headings label")].find((l) => l.textContent === name)!;
    label.querySelector("input")!.click();
  };
  const visible = () =>
    [...root.querySelectorAll<HTMLTextAreaElement>(".body textarea:not([hidden])")].map((t) => t.value);

  it("each heading has its own button that hides it and keeps its text", () => {
    open();
    button("Hide title").click();
    expect(visible()[0]).toBe("Saturday errands");
    button("Hide subheading").click();
    expect(visible()[0]).toBe("Buy milk");
    vi.runAllTimers();
    expect(saved()).toMatchObject({
      title: "Today", hideTitle: true, subheading: "Saturday errands", hideSubheading: true,
    });
  });

  it("offers to show only what is hidden, next to the buttons that add items", () => {
    open({ hideTitle: true });
    expect([button("Show title").hidden, button("Show subheading").hidden]).toEqual([false, true]);
    button("Show title").click();
    expect(button("Show title").hidden).toBe(true);
    expect(document.activeElement).toBe(box("title"));
    expect(visible().slice(0, 3)).toEqual(["Today", "Saturday errands", "Buy milk"]);
  });

  it("the keyboard goes to the next line when its own line is hidden", () => {
    open();
    button("Hide title").click();
    expect(document.activeElement).toBe(box("subheading"));
    button("Hide subheading").click();
    expect(document.activeElement).toBe(boxes()[0]);
  });

  it("works when the note is locked", () => {
    const editor = open({ locked: true });
    button("Hide title").click();
    expect(editor.read()).toMatchObject({ hideTitle: true, locked: true });
    button("Show title").click();
    expect(editor.read().hideTitle).toBe(false);
  });

  it("the ticks in the panel follow the buttons", () => {
    open();
    button("Look and layout").click();
    button("Hide title").click();
    const ticks = () => [...root.querySelectorAll<HTMLInputElement>(".headings input")].map((t) => t.checked);
    expect(ticks()).toEqual([false, true]);
    button("Show title").click();
    expect(ticks()).toEqual([true, true]);
  });

  it("the panel starts with the headings, so that they are in view on a short note", () => {
    open();
    button("Look and layout").click();
    expect(root.querySelector(".panel .field, .panel .swatches")!.querySelector(".headings")).not.toBeNull();
  });

  it("puts the first item at the very top, and below them again when shown", () => {
    open();
    button("Look and layout").click();
    toggle("Title");
    toggle("Subheading");
    expect(visible()[0]).toBe("Buy milk");
    // Moving another item up makes that one the top line.
    press(boxes()[1]!, "ArrowUp", { altKey: true });
    expect(visible()[0]).toBe("Call the bank");
    toggle("Title");
    toggle("Subheading");
    expect(visible().slice(0, 3)).toEqual(["Today", "Saturday errands", "Call the bank"]);
  });

  it("saves the choice and keeps the hidden text", () => {
    open();
    button("Look and layout").click();
    toggle("Title");
    vi.runAllTimers();
    expect(saved()).toMatchObject({ title: "Today", hideTitle: true, hideSubheading: false });
  });

  it("opens hidden, with the switches matching", () => {
    open({ hideSubheading: true });
    expect([box("title").hidden, box("subheading").hidden]).toEqual([false, true]);
    button("Look and layout").click();
    const ticks = [...root.querySelectorAll<HTMLInputElement>(".headings input")].map((t) => t.checked);
    expect(ticks).toEqual([true, false]);
  });

  it("typing skips what is hidden", () => {
    open({ hideSubheading: true });
    press(box("title"), "Enter");
    expect(document.activeElement).toBe(boxes()[0]);
    open({ hideTitle: true, hideSubheading: true }).focusFirst();
    expect(document.activeElement).toBe(boxes()[0]);
  });
});

describe("dragging items", () => {
  const HEIGHT = 20;
  /** jsdom has no layout. The bar is at 0 to 28, then any headings, then the items. */
  function layOut(scrolled = 0): void {
    const headings = () => root.querySelectorAll(".heading:not([hidden])").length * HEIGHT;
    const at = (top: number, height: number) => ({ top, height, bottom: top + height }) as DOMRect;
    vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(function (this: Element) {
      if (this.classList.contains("body")) return at(28, 300);
      const index = [...(this.parentElement?.children ?? [])].indexOf(this);
      return this.classList.contains("item") ? at(28 + headings() - scrolled + index * HEIGHT, HEIGHT) : at(0, 0);
    });
  }
  const pointer = (type: string, on: Element, clientY = 0) =>
    on.dispatchEvent(Object.assign(new MouseEvent(type, { button: 0, clientY, bubbles: true, cancelable: true }), { pointerId: 1 }));
  function drag(row: number, ...stops: number[]): void {
    const grip = root.querySelectorAll(".grip")[row]!;
    pointer("pointerdown", grip);
    for (const y of stops) pointer("pointermove", grip, y);
    pointer("lostpointercapture", grip);
  }
  const order = (editor: NoteEditor) => editor.read().items.map((i) => i.text);

  beforeEach(() => {
    Element.prototype.setPointerCapture = vi.fn();
  });
  afterEach(() => vi.restoreAllMocks());

  it("with both headings hidden, the last item can go to the very top and is saved there", () => {
    const editor = open({ hideTitle: true, hideSubheading: true });
    layOut();
    drag(2, 40, 30);
    expect(order(editor)).toEqual(["Ask about fees", "Buy milk", "Call the bank"]);
    vi.runAllTimers();
    expect(saved().items[0]!.text).toBe("Ask about fees");
  });

  it("a drag that ends over the bar, or above the note, lands at the very top", () => {
    for (const y of [10, -50]) {
      const editor = open({ hideTitle: true, hideSubheading: true });
      layOut();
      drag(2, y);
      expect(order(editor)[0], String(y)).toBe("Ask about fees");
    }
  });

  it("also when the list is scrolled down", () => {
    const items = Array.from({ length: 30 }, (_, i) => ({ kind: "tick" as const, text: String(i), done: false }));
    const editor = open({ hideTitle: true, hideSubheading: true, items });
    layOut(300);
    drag(20, 10);
    expect(order(editor).slice(0, 3)).toEqual(["20", "0", "1"]);
  });

  it("stops below the headings that are showing", () => {
    const editor = open({ hideTitle: true });
    layOut();
    drag(2, 10);
    expect(order(editor)[0]).toBe("Ask about fees");
    const lines = [...root.querySelectorAll<HTMLTextAreaElement>(".body textarea:not([hidden])")].map((t) => t.value);
    expect(lines.slice(0, 2)).toEqual(["Saturday errands", "Ask about fees"]);
  });

  it("marks the item while it is being dragged", () => {
    open();
    layOut();
    const grip = root.querySelector(".grip")!;
    pointer("pointerdown", grip);
    expect(root.querySelector(".item")!.classList.contains("dragging")).toBe(true);
    pointer("lostpointercapture", grip);
    expect(root.querySelector(".dragging, .sorting")).toBeNull();
  });
});

describe("keyboard", () => {
  const mover = () => root.querySelector(".mover")!;

  it("arrow keys on the bar move the note, and Shift resizes it", () => {
    open();
    press(mover(), "ArrowLeft");
    press(mover(), "ArrowDown", { shiftKey: true });
    expect(actions.nudge.mock.calls).toEqual([[-10, 0, 0, 0], [0, 0, 0, 10]]);
  });

  it("does neither when locked", () => {
    open({ locked: true });
    press(mover(), "ArrowLeft");
    expect(actions.nudge).not.toHaveBeenCalled();
  });

  it("the empty part of the bar can still be dragged", () => {
    open();
    mover().dispatchEvent(new MouseEvent("mousedown", { button: 0, bubbles: true }));
    expect(actions.drag).toHaveBeenCalledTimes(1);
  });

  it("has shortcuts for a new note, the next note and help", () => {
    const editor = open();
    const key = (key: string, more = {}) => editor.onKey(new KeyboardEvent("keydown", { key, ...more }));
    expect(key("n", { ctrlKey: true })).toBe(true);
    expect(key("Tab", { ctrlKey: true })).toBe(true);
    expect(key("F1")).toBe(true);
    expect(key("n")).toBe(false);
    expect(key("Tab")).toBe(false);
    for (const action of [actions.newNote, actions.nextNote, actions.help]) expect(action).toHaveBeenCalledTimes(1);
  });

  it("blocks browser keys but not editing keys", () => {
    const blocked = (key: string, more = {}) => isBrowserKey(new KeyboardEvent("keydown", { key, ...more }));
    for (const key of ["r", "p", "f", "P"]) expect(blocked(key, { ctrlKey: true }), key).toBe(true);
    expect(blocked("F5")).toBe(true);
    for (const key of ["c", "v", "x", "z", "a", "y"]) expect(blocked(key, { ctrlKey: true }), key).toBe(false);
    for (const key of ["r", "p", "Enter"]) expect(blocked(key), key).toBe(false);
    // AltGr types characters on many keyboards, and arrives as Ctrl and Alt together.
    expect(blocked("s", { ctrlKey: true, altKey: true })).toBe(false);
  });
});

describe("style", () => {
  it("changes colour, font and size", async () => {
    const editor = open();
    button("Look and layout").click();
    button("Slate").click();
    await vi.waitFor(() => expect(root.querySelector("option[value=Arial]")).not.toBeNull());
    const font = root.querySelector("select")!;
    font.value = "Arial";
    font.dispatchEvent(new Event("change"));
    const size = root.querySelector<HTMLInputElement>("input[type=range]")!;
    size.value = "22";
    size.dispatchEvent(new Event("input"));
    expect(editor.read().style).toEqual({ background: "#2e3440", font: "Arial", fontSize: 22 });
  });

  it("keeps a font that is not installed on this computer", async () => {
    const editor = open({ style: { background: "#ffe27a", font: "Gone Sans", fontSize: 15 } });
    button("Look and layout").click();
    await vi.waitFor(() => expect(root.querySelector("option[value=Arial]")).not.toBeNull());
    expect(root.querySelector("select")!.value).toBe("Gone Sans");
    expect(editor.read().style.font).toBe("Gone Sans");
  });

  it("text is readable on every preset and on awkward colours", () => {
    for (const hex of [...COLOURS.map(([, hex]) => hex), "#000000", "#ffffff", "#808080", "#ff0000", "#0000ff"])
      expect(contrast(hex, inkFor(hex)), hex).toBeGreaterThan(4);
  });
});

describe("deleting", () => {
  it("saves the newest text first, then offers to undo", async () => {
    const editor = open();
    boxes()[0]!.value = "Changed just now";
    boxes()[0]!.dispatchEvent(new Event("input"));
    button("Delete note").click();
    await vi.waitFor(() => expect(root.querySelector(".undo")).not.toBeNull());
    expect(saved().items[0]!.text).toBe("Changed just now");
    root.querySelector<HTMLButtonElement>(".undo button")!.click();
    await vi.waitFor(() => expect(root.querySelector(".undo")).toBeNull());
    vi.advanceTimersByTime(60_000);
    expect(actions.close).not.toHaveBeenCalled();
    expect(editor.read().title).toBe("Today");
  });

  it("closes after the time to undo has passed", async () => {
    open();
    button("Delete note").click();
    await vi.waitFor(() => expect(root.querySelector(".undo")).not.toBeNull());
    vi.advanceTimersByTime(20_000);
    expect(actions.close).toHaveBeenCalledTimes(1);
  });

  it("closes a blank note at once", async () => {
    open({ title: "", subheading: "", items: [{ kind: "tick", text: "", done: false }] });
    button("Delete note").click();
    await vi.waitFor(() => expect(actions.close).toHaveBeenCalled());
  });
});

describe("messages", () => {
  it("says when saving fails, and stops saying it once it works", () => {
    const editor = open();
    editor.showSaved(false);
    expect(root.textContent).toContain("could not be saved");
    editor.showSaved(true);
    expect(root.textContent).not.toContain("could not be saved");
  });

  it("a blocked note shows only the message", () => {
    open({}, { blocked: true, notice: "Install the newest version" });
    expect(root.textContent).toContain("Install the newest version");
    expect(root.querySelector("textarea")).toBeNull();
  });
});
