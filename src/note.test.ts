// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";
import { COLOURS, type Content, type NoteView } from "./model";
import { contrast, inkFor } from "./colour";
import { NoteEditor, type Actions } from "./note";

const content = (part: Partial<Content> = {}): Content => ({
  title: "Today",
  subheading: "Saturday errands",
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

describe("style", () => {
  it("changes colour, font and size", async () => {
    const editor = open();
    button("Colour and font").click();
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
    button("Colour and font").click();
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
