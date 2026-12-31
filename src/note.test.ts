// @vitest-environment jsdom
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { COLOURS, type Content, type NoteView } from "./model";
import { isBrowserKey } from "./browser-keys";
import { contrast, inkFor, mix, softShare } from "./colour";
import { linksIn } from "./links";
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
  finishedLast: false,
  style: { background: "#ffe27a", font: "Nunito", fontSize: 15, solid: 100 },
  locked: false,
  ...part,
});

let root: HTMLElement;
let actions: { [K in keyof Actions]: ReturnType<typeof vi.fn<Actions[K]>> };

function open(part: Partial<Content> = {}, view: Partial<NoteView> = {}): NoteEditor {
  return new NoteEditor(root, { content: content(part), notice: null, blocked: false, shrunk: false, tip: null, generation: 0, ...view }, actions);
}
const boxes = () => [...root.querySelectorAll<HTMLTextAreaElement>(".item textarea")];
const button = (name: string) => root.querySelector<HTMLButtonElement>(`[aria-label="${name}"]`)!;
const press = (on: Element, key: string, more: KeyboardEventInit = {}) =>
  on.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true, ...more }));
const paste = (on: Element, text: string) =>
  on.dispatchEvent(
    Object.assign(new Event("paste", { bubbles: true, cancelable: true }), { clipboardData: { getData: () => text } }),
  );
/** Like a person: the cursor is in the box, and each letter arrives by itself. */
function type(box: HTMLTextAreaElement, text: string): void {
  box.focus();
  for (const letter of text) {
    press(box, letter);
    box.setRangeText(letter, box.selectionStart, box.selectionEnd, "end");
    box.dispatchEvent(new InputEvent("input", { data: letter, bubbles: true }));
  }
}
const ticks = () => [...root.querySelectorAll<HTMLInputElement>(".item input")];
const texts = (editor: NoteEditor) => editor.read().items.map((i) => i.text);
const list = (...items: string[]): Partial<Content> => ({
  items: items.map((text) =>
    text.startsWith("#")
      ? { kind: "text", text: text.slice(1), done: false }
      : { kind: "tick", text: text.replace("*", ""), done: text.startsWith("*") },
  ),
});
const key = (editor: NoteEditor, key: string, more: KeyboardEventInit = {}) =>
  editor.onKey(new KeyboardEvent("keydown", { key, ctrlKey: true, ...more }));
const saved = () => actions.save.mock.lastCall![0];
/** Long enough for everything that happens by itself after a change. */
const settle = () => vi.advanceTimersByTime(20_000);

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
    dragLabel: vi.fn(),
    resize: vi.fn(),
    nudge: vi.fn(),
    shrink: vi.fn(),
    seeThrough: vi.fn(),
    nextNote: vi.fn(),
    help: vi.fn(),
    settings: vi.fn(),
    copy: vi.fn<Actions["copy"]>().mockResolvedValue(),
    find: vi.fn(),
    openLink: vi.fn<Actions["openLink"]>().mockResolvedValue(),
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
    settle();
    expect(actions.save).toHaveBeenCalledTimes(1);
    expect(saved().items[1]!.text).toBe("Buy");
  });

  it("saves a tick, also when the note is locked", () => {
    open({ locked: true });
    ticks()[1]!.click();
    settle();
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
    paste(boxes()[0]!, "one\r\n\r\n two \nthree");
    expect(editor.read().items.map((i) => i.text)).toEqual(["aone", "two", "threeb"]);
  });
});

describe("undo", () => {
  /** Does something, and checks that it can be undone and redone completely, and is saved. */
  function check(part: Partial<Content>, change: (editor: NoteEditor) => void): NoteEditor {
    const editor = open(part);
    const before = editor.read();
    change(editor);
    settle();
    const after = editor.read();
    expect(after).not.toEqual(before);
    key(editor, "z");
    expect(editor.read()).toEqual(before);
    settle();
    expect(saved()).toEqual(before);
    key(editor, "y");
    expect(editor.read()).toEqual(after);
    button("Undo").click();
    expect(editor.read()).toEqual(before);
    button("Redo").click();
    settle();
    expect(saved()).toEqual(after);
    return editor;
  }

  it("takes back each kind of change to the list", () => {
    check(list("*one", "two", "three"), () => root.querySelectorAll<HTMLElement>(".remove")[0]!.click());
    check(list("one"), () => (boxes()[0]!.setSelectionRange(1, 1), press(boxes()[0]!, "Enter")));
    check(list("one", "*two"), () => (boxes()[1]!.setSelectionRange(0, 0), press(boxes()[1]!, "Backspace")));
    check(list("one"), () => paste(boxes()[0]!, "a\nb\nc"));
    check(list("one", "two"), () => press(boxes()[0]!, "ArrowDown", { altKey: true }));
    check(list("one", "two"), () => ticks()[0]!.click());
    check(list("*one", "two", "*three"), () => button_("Clear finished").click());
    check(list("*one", "two", "*three"), () => button_("Untick all").click());
    check(list("one"), () => button_("Text").click());
    check({}, () => button("Hide title").click());
  });
  const button_ = (text: string) =>
    [...root.querySelectorAll<HTMLButtonElement>(".adders button")].find((b) => b.textContent === text)!;

  it("puts an item back in its place with its tick, with the cursor at its end", () => {
    const editor = open(list("one", "*two", "three"));
    boxes()[0]!.focus();
    root.querySelectorAll<HTMLElement>(".remove")[1]!.click();
    expect(texts(editor)).toEqual(["one", "three"]);
    key(editor, "z");
    expect(editor.read().items[1]).toEqual({ kind: "tick", text: "two", done: true });
    expect(document.activeElement).toBe(boxes()[1]);
    expect(boxes()[1]!.selectionStart).toBe(3);
  });

  it("offers Undo for ten seconds after an item is deleted", () => {
    const editor = open();
    root.querySelector<HTMLElement>(".remove")!.click();
    expect(root.textContent).toContain("Item deleted");
    root.querySelector<HTMLElement>(".messages button")!.click();
    expect(editor.read()).toEqual(content());
    expect(root.textContent).not.toContain("Item deleted");

    root.querySelector<HTMLElement>(".remove")!.click();
    vi.advanceTimersByTime(9_000);
    expect(root.textContent).toContain("Item deleted");
    vi.advanceTimersByTime(2_000);
    expect(root.textContent).not.toContain("Item deleted");
  });

  it("that button brings the item back and keeps what was typed since", () => {
    const editor = open(list("one", "two", "three"));
    root.querySelectorAll<HTMLElement>(".remove")[1]!.click();
    type(boxes()[1]!, "!");
    root.querySelector<HTMLElement>(".messages button")!.click();
    expect(texts(editor)).toEqual(["one", "two", "three!"]);
  });

  it("does not offer to bring back an empty item, and Ctrl+Z ends the offer", () => {
    const editor = open(list("one", ""));
    root.querySelectorAll<HTMLElement>(".remove")[1]!.click();
    expect(root.textContent).not.toContain("deleted");
    root.querySelector<HTMLElement>(".remove")!.click();
    key(editor, "z");
    expect(root.textContent).not.toContain("deleted");
    expect(texts(editor)).toEqual(["one"]);
  });

  it("never hides that saving failed", () => {
    const editor = open();
    editor.showSaved(false);
    root.querySelector<HTMLElement>(".remove")!.click();
    expect(root.textContent).toContain("could not be saved");
    expect(root.textContent).toContain("Item deleted");
    editor.showSaved(true);
    expect(root.textContent).toContain("Item deleted");
  });

  it("groups typing into steps, by place and by pause", () => {
    const editor = open(list("", ""));
    type(boxes()[0]!, "Buy");
    vi.advanceTimersByTime(3_000);
    type(boxes()[0]!, " milk");
    type(boxes()[1]!, "Bread");
    key(editor, "z");
    expect(texts(editor)).toEqual(["Buy milk", ""]);
    key(editor, "z");
    expect(texts(editor)).toEqual(["Buy", ""]);
    expect(boxes()[0]!.selectionStart).toBe(3);
    key(editor, "z");
    expect(texts(editor)).toEqual(["", ""]);
    key(editor, "z");
    for (let i = 0; i < 9; i++) key(editor, "Z", { shiftKey: true });
    expect(texts(editor)).toEqual(["Buy milk", "Bread"]);
  });

  it("works across a mix of typing and changes to the list", () => {
    const editor = open(list("ab"));
    boxes()[0]!.focus();
    boxes()[0]!.setSelectionRange(1, 1);
    press(boxes()[0]!, "Enter");
    type(boxes()[1]!, "x");
    expect(texts(editor)).toEqual(["a", "xb"]);
    key(editor, "z");
    key(editor, "z");
    expect(texts(editor)).toEqual(["ab"]);
    expect([document.activeElement, boxes()[0]!.selectionStart]).toEqual([boxes()[0], 1]);
  });

  it("a new change ends what could be redone", () => {
    const editor = open(list("one"));
    type(boxes()[0]!, "!");
    key(editor, "z");
    expect(button("Redo").hidden).toBe(false);
    type(boxes()[0]!, "?");
    expect(button("Redo").hidden).toBe(true);
    key(editor, "y");
    expect(texts(editor)).toEqual(["one?"]);
  });

  it("keeps 50 steps", () => {
    const editor = open(list("a", "b"));
    for (let i = 0; i < 61; i++) press(boxes()[0]!, "ArrowDown", { altKey: true });
    for (let i = 0; i < 80; i++) key(editor, "z");
    // An odd number of moves, less an even number that was undone.
    expect(texts(editor)).toEqual(["b", "a"]);
    expect(button("Undo").hidden).toBe(true);
  });

  it("a word in Japanese is one step, and is left alone until it is confirmed", () => {
    const editor = open(list(""));
    const box = boxes()[0]!;
    box.focus();
    press(box, "Process", { isComposing: false });
    box.dispatchEvent(new CompositionEvent("compositionstart", { bubbles: true }));
    for (const text of ["に", "にほ", "にほん"]) {
      box.value = text;
      box.dispatchEvent(new InputEvent("input", { isComposing: true, bubbles: true }));
      key(editor, "z");
      expect(box.value).toBe(text);
    }
    box.value = "日本";
    box.dispatchEvent(new InputEvent("input", { isComposing: true, bubbles: true }));
    box.dispatchEvent(new CompositionEvent("compositionend", { bubbles: true }));
    key(editor, "z");
    expect(texts(editor)).toEqual([""]);
    key(editor, "y");
    expect(texts(editor)).toEqual(["日本"]);
  });

  it("replaces the browser's own undo, and works on other keyboards", () => {
    const editor = open(list("one"));
    type(boxes()[0]!, "!");
    const native = new InputEvent("beforeinput", { inputType: "historyUndo", bubbles: true, cancelable: true });
    boxes()[0]!.dispatchEvent(native);
    expect(native.defaultPrevented).toBe(true);
    expect(texts(editor)).toEqual(["one"]);
    key(editor, "y");
    // The Z key of a Russian keyboard, and a German one, where Z and Y have changed places.
    key(editor, "я", { code: "KeyZ" });
    expect(texts(editor)).toEqual(["one"]);
    key(editor, "y", { code: "KeyZ" });
    expect(texts(editor)).toEqual(["one!"]);
  });

  it("brings back a note that was just deleted", async () => {
    const editor = open();
    button("Delete note").click();
    await vi.waitFor(() => expect(root.querySelector(".undo")).not.toBeNull());
    key(editor, "z");
    expect(actions.undoDelete).toHaveBeenCalled();
  });
});

describe("joining items and limits", () => {
  it("Backspace at the start joins an item to the one above, which keeps its tick", () => {
    const editor = open(list("*Buy ", "milk"));
    boxes()[1]!.focus();
    boxes()[1]!.setSelectionRange(0, 0);
    press(boxes()[1]!, "Backspace");
    expect(editor.read().items).toEqual([{ kind: "tick", text: "Buy milk", done: true }]);
    expect(boxes()[0]!.selectionStart).toBe(4);
  });

  it("does nothing in the first item, with text selected, or in the middle of the text", () => {
    const editor = open(list("one", "two"));
    boxes()[0]!.setSelectionRange(0, 0);
    press(boxes()[0]!, "Backspace");
    boxes()[1]!.setSelectionRange(0, 2);
    press(boxes()[1]!, "Backspace");
    boxes()[1]!.setSelectionRange(1, 1);
    press(boxes()[1]!, "Backspace");
    boxes()[1]!.setSelectionRange(0, 0);
    press(boxes()[1]!, "Backspace", { isComposing: true });
    expect(texts(editor)).toEqual(["one", "two"]);
  });

  it("joining to an empty item keeps the tick of the one with the text", () => {
    const editor = open(list("", "*two"));
    boxes()[1]!.setSelectionRange(0, 0);
    press(boxes()[1]!, "Backspace");
    expect(editor.read().items).toEqual([{ kind: "tick", text: "two", done: true }]);
  });

  it("stops at 2,000 items when pasting, and says so", () => {
    const editor = open(list("a", "b"));
    paste(boxes()[1]!, Array.from({ length: 2500 }, (_, i) => `line ${i}`).join("\n"));
    expect(editor.read().items).toHaveLength(2000);
    expect(editor.read().items.at(-1)!.text).toBe("line 1998");
    expect(root.textContent).toContain("501 lines were left out");
    press(boxes()[0]!, "Enter");
    expect(editor.read().items).toHaveLength(2000);
  });
});

describe("finished items", () => {
  const states = (editor: NoteEditor) => editor.read().items.map((i) => (i.done ? "*" : "") + i.text);
  const wait = () => vi.advanceTimersByTime(800);
  const tick = (i: number) => ticks()[i]!.click();

  it("stay where they are unless the note says otherwise", () => {
    const editor = open(list("a", "b"));
    tick(0);
    wait();
    expect(states(editor)).toEqual(["*a", "b"]);
  });

  it("move below the others after a moment, and back when unticked", () => {
    const editor = open({ ...list("a", "b", "c", "*d"), finishedLast: true });
    tick(0);
    expect(states(editor)).toEqual(["*a", "b", "c", "*d"]);
    wait();
    expect(states(editor)).toEqual(["b", "c", "*d", "*a"]);
    tick(3);
    wait();
    expect(states(editor)).toEqual(["b", "c", "a", "*d"]);
  });

  it("a tick that is taken back at once moves nothing", () => {
    const editor = open({ ...list("a", "b"), finishedLast: true });
    tick(0);
    vi.advanceTimersByTime(400);
    tick(0);
    wait();
    expect(states(editor)).toEqual(["a", "b"]);
  });

  it("stay between the text lines around them", () => {
    const editor = open({ ...list("#Food", "a", "b", "#Home", "c", "d"), finishedLast: true });
    tick(0);
    tick(2);
    wait();
    expect(states(editor)).toEqual(["Food", "b", "*a", "Home", "d", "*c"]);
    tick(1);
    tick(3);
    wait();
    expect(states(editor)).toEqual(["Food", "b", "a", "Home", "d", "c"]);
  });

  it("the tick and the move are one step to undo", () => {
    const editor = open({ ...list("a", "b"), finishedLast: true });
    tick(0);
    wait();
    key(editor, "z");
    expect(states(editor)).toEqual(["a", "b"]);
    wait();
    key(editor, "y");
    expect(states(editor)).toEqual(["b", "*a"]);
  });

  it("wait while someone is typing in them", () => {
    const editor = open({ ...list("a", "b"), finishedLast: true });
    tick(0);
    boxes()[0]!.focus();
    wait();
    wait();
    expect(states(editor)).toEqual(["*a", "b"]);
    boxes()[1]!.focus();
    wait();
    expect(states(editor)).toEqual(["b", "*a"]);
    expect(document.activeElement).toBe(boxes()[0]);
  });

  it("the switch sorts once, and turning it off changes no order", () => {
    const editor = open(list("*a", "b", "#x", "*c", "d", "*e"));
    button("Look and layout").click();
    const input = () => root.querySelector<HTMLInputElement>(".finished-last input")!;
    input().click();
    expect(states(editor)).toEqual(["b", "*a", "x", "d", "*c", "*e"]);
    expect(editor.read().finishedLast).toBe(true);
    input().click();
    expect(states(editor)).toEqual(["b", "*a", "x", "d", "*c", "*e"]);
    key(editor, "z");
    key(editor, "z");
    expect(states(editor)).toEqual(["*a", "b", "x", "*c", "d", "*e"]);
    expect(input().checked).toBe(false);
  });

  it("a new item goes above the finished ones", () => {
    const editor = open({ ...list("a", "*b"), finishedLast: true });
    [...root.querySelectorAll<HTMLButtonElement>(".adders button")].find((b) => b.textContent === "Item")!.click();
    expect(states(editor)).toEqual(["a", "", "*b"]);
  });

  it("can be cleared all at once, with the same Undo", () => {
    const editor = open(list("*a", "b", "*c"));
    const row = () => root.querySelector<HTMLElement>(".finished")!;
    expect(row().hidden).toBe(false);
    row().querySelector("button")!.click();
    expect(states(editor)).toEqual(["b"]);
    expect(row().hidden).toBe(true);
    expect(root.textContent).toContain("2 finished items cleared");
    type(boxes()[0]!, "!");
    root.querySelector<HTMLElement>(".messages button")!.click();
    expect(states(editor)).toEqual(["*a", "b!", "*c"]);
  });
});

describe("links", () => {
  const link = () => root.querySelector<HTMLButtonElement>(".link");

  it("an item with an address gets a button that opens it", () => {
    open(list("Read https://example.com/a?b=1, then sleep", "none"));
    expect(root.querySelectorAll(".link")).toHaveLength(1);
    expect(link()!.getAttribute("aria-label")).toBe("Open https://example.com/a?b=1");
    link()!.click();
    expect(actions.openLink).toHaveBeenCalledWith("https://example.com/a?b=1");
  });

  it("the button follows the text", () => {
    open(list("see "));
    expect(link()).toBeNull();
    type(boxes()[0]!, "www.example.com");
    expect(link()!.title).toContain("https://www.example.com/");
    boxes()[0]!.value = "see";
    boxes()[0]!.dispatchEvent(new InputEvent("input", { bubbles: true }));
    expect(link()).toBeNull();
  });

  it("says when the browser can't be opened", async () => {
    actions.openLink.mockRejectedValue("no");
    open(list("www.example.com"));
    link()!.click();
    await vi.waitFor(() => expect(root.textContent).toContain("could not be opened"));
  });

  it("finds web addresses and nothing else", () => {
    const found = (text: string) => linksIn(text).map((l) => [text.slice(l.start, l.end), l.address]);
    expect(found("(https://en.wikipedia.org/wiki/Note_(paper)).")).toEqual([
      ["https://en.wikipedia.org/wiki/Note_(paper)", "https://en.wikipedia.org/wiki/Note_(paper)"],
    ]);
    expect(found("HTTPS://A.example and www.b.example!")).toEqual([
      ["HTTPS://A.example", "https://a.example/"],
      ["www.b.example", "https://www.b.example/"],
    ]);
    // The first letter is Cyrillic, so this is not the site it looks like.
    expect(found("https://\u0430pple.com")[0]![1]).toBe("https://xn--pple-43d.com/");
    for (const text of [
      "file:///C:/x.exe", "javascript:alert(1)", "example.com", "me@www.example.com", "ftp://example.com",
      "https://", "www.", "https://bank.example@evil.example", "xhttps://example.com", "C:\\www.txt\\www",
    ])
      expect(found(text), text).toEqual([]);
  });
});

describe("a copy that is put back", () => {
  it("nothing that was typed before is saved after it", () => {
    const old = open(list("old"));
    type(boxes()[0]!, "!");
    old.close();
    const editor = open(list("back"));
    settle();
    expect(actions.save).not.toHaveBeenCalled();
    type(boxes()[0]!, "?");
    settle();
    expect(actions.save).toHaveBeenCalledTimes(1);
    expect(saved().items[0]!.text).toBe("back?");
    key(editor, "z");
    expect(texts(editor)).toEqual(["back"]);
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
    settle();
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
    settle();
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
    settle();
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

  it("goes on past the item that has the keyboard, which keeps it", () => {
    const editor = open({ hideTitle: true, hideSubheading: true });
    layOut();
    const typing = root.querySelectorAll<HTMLTextAreaElement>(".item textarea")[1]!;
    typing.focus();
    drag(2, 60, 10);
    expect(order(editor)[0]).toBe("Ask about fees");
    expect(document.activeElement).toBe(typing);
    // A browser ends a drag when the element that holds the pointer moves in the page, and
    // here the dragged item has to. jsdom doesn't do that, so look at what holds it.
    const holder = vi.mocked(Element.prototype.setPointerCapture).mock.contexts[0] as Element;
    expect(holder.closest(".item")).toBeNull();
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
    expect(editor.read().style).toEqual({ background: "#2e3440", font: "Arial", fontSize: 22, solid: 100 });
  });

  it("keeps a font that is not installed on this computer", async () => {
    const editor = open({ style: { background: "#ffe27a", font: "Gone Sans", fontSize: 15, solid: 100 } });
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
    vi.advanceTimersByTime(4_000);
    expect(actions.close).not.toHaveBeenCalled();
    vi.advanceTimersByTime(2_000);
    expect(actions.close).toHaveBeenCalledTimes(1);
  });

  it("closes straight away with the cross, but not with the second click of a double click", async () => {
    open();
    button("Delete note").click();
    await vi.waitFor(() => expect(root.querySelector(".undo")).not.toBeNull());
    expect(document.activeElement!.textContent).toBe("Undo");
    button("Close now").dispatchEvent(new MouseEvent("click", { bubbles: true, detail: 2 }));
    expect(actions.close).not.toHaveBeenCalled();
    button("Close now").click();
    expect(actions.close).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(60_000);
    expect(actions.close).toHaveBeenCalledTimes(1);
    expect(actions.undoDelete).not.toHaveBeenCalled();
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

describe("Find or add", () => {
  it("opens with Ctrl+F", () => {
    key(open(), "f");
    expect(actions.find).toHaveBeenCalled();
  });

  it("ticks an item that has moved, and that can be undone here", () => {
    const editor = open();
    expect(editor.apply({ do: "tick", index: 0, text: "Call the bank", done: true })).toBeNull();
    expect(editor.read().items.map((i) => i.done)).toEqual([true, true, false]);
    editor.undo();
    expect(editor.read().items.map((i) => i.done)).toEqual([true, false, false]);
  });

  it("changes nothing when the item is gone or can't be ticked", () => {
    const editor = open();
    expect(editor.apply({ do: "tick", index: 0, text: "Buy bread", done: true })).toBe("item-gone");
    expect(editor.apply({ do: "tick", index: 2, text: "Ask about fees", done: true })).toBe("item-gone");
    expect(editor.read()).toEqual(content());
  });

  it("keeps what was being typed, and the cursor", async () => {
    const editor = open();
    type(boxes()[1]!, "!");
    const cursor = boxes()[1]!.selectionStart;
    editor.apply({ do: "add", text: "Eggs" });
    await editor.flush();
    expect(saved().items.map((i) => i.text)).toContain("Eggs");
    expect(saved().items.some((i) => i.text.includes("!"))).toBe(true);
    expect(document.activeElement).toBe(boxes()[1]);
    expect(boxes()[1]!.selectionStart).toBe(cursor);
  });

  it("loses nothing that is being typed while an item is ticked from elsewhere", async () => {
    const editor = open();
    type(boxes()[1]!, "!");
    const typed = texts(editor);
    const cursor = boxes()[1]!.selectionStart;
    const other = editor.read().items.findIndex((i) => i.kind === "tick" && !i.done);
    expect(editor.apply({ do: "tick", index: other, text: typed[other]!, done: true })).toBeNull();
    await editor.flush();
    expect(saved().items.map((i) => i.text)).toEqual(typed);
    expect(saved().items[other]!.done).toBe(true);
    expect(document.activeElement).toBe(boxes()[1]);
    expect(boxes()[1]!.selectionStart).toBe(cursor);
  });

  it("adds at the end, above finished items when those are last", () => {
    const editor = open({ ...list("one", "two", "*old"), finishedLast: true });
    editor.apply({ do: "add", text: "three" });
    expect(texts(editor)).toEqual(["one", "two", "three", "old"]);
    expect(texts(open({ ...list("one", "*old") }))).toEqual(["one", "old"]);
  });

  it("uses the empty item that a new note starts with", () => {
    const editor = open(list(""));
    editor.apply({ do: "add", text: "www.example.com" });
    editor.apply({ do: "add", text: "two" });
    expect(texts(editor)).toEqual(["www.example.com", "two"]);
    expect(root.querySelectorAll(".link")).toHaveLength(1);
  });

  it("says so when the note is full", () => {
    const editor = open(list(...Array.from({ length: 2000 }, () => "x")));
    expect(editor.apply({ do: "add", text: "one more" })).toBe("full");
  });

  it("moves an item that was ticked there to the bottom", () => {
    const editor = open({ ...list("one", "two"), finishedLast: true });
    editor.apply({ do: "tick", index: 0, text: "one", done: true });
    vi.advanceTimersByTime(1000);
    expect(texts(editor)).toEqual(["two", "one"]);
  });

  it("ticks both of two items with the same text, also when the first one has moved", () => {
    const editor = open({ ...list("Milk", "Milk", "Eggs"), finishedLast: true });
    editor.apply({ do: "tick", index: 0, text: "Milk", done: true });
    vi.advanceTimersByTime(1000);
    expect(texts(editor)).toEqual(["Milk", "Eggs", "Milk"]);
    // A phone still has the list from before that.
    editor.apply({ do: "tick", index: 1, text: "Milk", done: true });
    expect(editor.read().items.filter((i) => i.done)).toHaveLength(2);
  });

  it("does not tick the twin of an item that is already ticked", () => {
    const editor = open(list("*Milk", "Milk"));
    expect(editor.apply({ do: "tick", index: 0, text: "Milk", done: true })).toBeNull();
    expect(editor.read().items.map((i) => i.done)).toEqual([true, false]);
  });

  it("says that it is busy while a word is not confirmed yet", () => {
    const editor = open();
    boxes()[1]!.dispatchEvent(new Event("compositionstart", { bubbles: true }));
    expect(editor.apply({ do: "tick", index: 1, text: "Call the bank", done: true })).toBe("busy");
    boxes()[1]!.dispatchEvent(new Event("compositionend", { bubbles: true }));
  });

  const drop = (index: number, text: string, more: { done?: boolean; id?: string } = {}) =>
    ({ do: "delete", index, text, done: false, id: "7-1", ...more }) as const;

  it("deletes an item for a phone, and that can be undone in both ways", async () => {
    const editor = open();
    expect(editor.apply(drop(0, "Call the bank"))).toBeNull();
    expect(texts(editor)).toEqual(["Buy milk", "Ask about fees"]);
    root.querySelector<HTMLButtonElement>('[data-kind="undo"] button')!.click();
    expect(editor.read()).toEqual(content());

    editor.apply(drop(1, "Call the bank", { id: "7-2" }));
    settle();
    key(editor, "z");
    expect(editor.read()).toEqual(content());
  });

  it("deletes nothing when the text has changed", () => {
    const editor = open();
    expect(editor.apply(drop(1, "Call the bank!"))).toBe("item-gone");
    expect(editor.read()).toEqual(content());
    expect(root.querySelector('[data-kind="undo"]')).toBeNull();
  });

  it("deletes the right one of two items with the same text", () => {
    const editor = open(list("*Milk", "Eggs", "Milk"));
    // By its tick first, because a ticked item can have moved.
    editor.apply(drop(2, "Milk", { done: true }));
    expect(editor.read().items.map((i) => [i.text, i.done])).toEqual([["Eggs", false], ["Milk", false]]);
    const twins = open(list("Milk", "Eggs", "Milk", "Tea"));
    twins.apply(drop(2, "Milk"));
    expect(texts(twins)).toEqual(["Milk", "Eggs", "Tea"]);
  });

  it("does what has the same number only once, and tells that number with the save", async () => {
    const editor = open(list("Milk", "Milk"));
    const add = { do: "add", text: "Eggs", id: "7-1" } as const;
    expect(editor.apply(add)).toBeNull();
    expect(editor.apply(add)).toBeNull();
    expect(editor.apply(drop(0, "Milk", { id: "7-2" }))).toBeNull();
    expect(editor.apply(drop(0, "Milk", { id: "7-2" }))).toBeNull();
    expect(texts(editor)).toEqual(["Milk", "Eggs"]);
    await editor.flush();
    expect(actions.save.mock.lastCall![1]).toEqual(["7-1", "7-2"]);
    editor.apply({ ...add, id: "7-3" });
    await editor.flush();
    expect(actions.save.mock.lastCall![1]).toEqual(["7-3"]);
    expect(texts(editor)).toEqual(["Milk", "Eggs", "Eggs"]);
  });

  it("does it later when it was busy or full, and does not count that as done", () => {
    const editor = open(list(...Array.from({ length: 2000 }, () => "x")));
    const add = { do: "add", text: "Milk", id: "7-1" } as const;
    expect(editor.apply(add)).toBe("full");
    boxes()[1]!.dispatchEvent(new Event("compositionstart", { bubbles: true }));
    expect(editor.apply(drop(5, "x", { id: "7-2" }))).toBe("busy");
    boxes()[1]!.dispatchEvent(new Event("compositionend", { bubbles: true }));
    expect(editor.apply(drop(5, "x", { id: "7-2" }))).toBeNull();
    expect(editor.apply(add)).toBeNull();
    expect(texts(editor).at(-1)).toBe("Milk");
  });

  it("leaves the keyboard where it is when a phone deletes something else", () => {
    const editor = open(list("one", "two", "three"));
    type(boxes()[2]!, "!");
    const box = boxes()[2]!;
    const cursor = box.selectionStart;
    editor.apply(drop(0, "one"));
    expect(document.activeElement).toBe(box);
    expect(box.selectionStart).toBe(cursor);
    // The one with the keyboard goes: then it moves on, as with the cross.
    editor.apply(drop(1, box.value, { id: "7-2" }));
    expect(document.activeElement).toBe(boxes()[0]);
  });

  it("shows where it is for a moment, with the keyboard in the item", () => {
    const editor = open();
    editor.point({ index: 1, text: "Call the bank" });
    expect(document.activeElement).toBe(boxes()[1]);
    expect(root.classList.contains("found")).toBe(true);
    vi.advanceTimersByTime(2500);
    expect(root.classList.contains("found")).toBe(false);
  });
});

describe("dates", () => {
  // A Monday.
  beforeEach(() => vi.setSystemTime(new Date(2026, 0, 5, 10)));
  const dated = (...items: [text: string, due?: string][]): Partial<Content> => ({
    items: items.map(([text, due]) => ({
      kind: text.startsWith("#") ? ("text" as const) : ("tick" as const),
      text: text.replace(/^[#*]/, ""),
      done: text.startsWith("*"),
      ...(due && { due }),
    })),
  });
  const dates = (editor: NoteEditor) => editor.read().items.map((i) => `${i.done ? "*" : ""}${i.text} ${i.due ?? "-"}`);
  const labels = () => [...root.querySelectorAll<HTMLElement>(".item .due")].map((b) => b.textContent);
  const due = (i: number) => root.querySelectorAll<HTMLButtonElement>(".item .due")[i]!;
  const choice = () => root.querySelector<HTMLElement>(".dates");
  const choose = (name: string) =>
    [...choice()!.querySelectorAll("button")].find((b) => b.textContent === name)!.click();
  const at = (i: number, start: number, end = start) => {
    boxes()[i]!.focus();
    boxes()[i]!.setSelectionRange(start, end);
  };
  const ctrlD = (i: number) => press(boxes()[i]!, "d", { ctrlKey: true });

  it("an item without one has only a button that is hidden, and a text line has nothing", () => {
    const editor = open(dated(["a"], ["#b"]));
    expect(labels()).toEqual([""]);
    expect(due(0).classList.contains("none")).toBe(true);
    expect(editor.read().items[0]).not.toHaveProperty("due");
    expect(boxes()[0]!.hasAttribute("aria-description")).toBe(false);
  });

  it("are shown as a label, with the full date for the tooltip and screen readers", () => {
    open(dated(["a", "2026-01-05"], ["b", "2026-01-02"], ["*c", "2026-01-02"], ["d", "2026-01-09"]));
    expect(labels()).toEqual(["Today", "3 days late", "Fri 2 Jan", "Fri 9 Jan"]);
    expect(due(1).getAttribute("aria-label")).toBe("Late. Due Friday 2 January 2026");
    expect(due(1).title).toContain("Late. Due Friday 2 January 2026");
    expect(boxes()[1]!.getAttribute("aria-description")).toBe("Late. Due Friday 2 January 2026");
    expect([0, 1, 2, 3].map((i) => due(i).classList.contains("late"))).toEqual([false, true, false, false]);
  });

  it("go below a text that is too long for one line, until the date is removed", () => {
    const tall = vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(40);
    const editor = open(dated(["long", "2026-01-09"]));
    boxes()[0]!.style.lineHeight = "20px";
    editor.fitAll();
    const row = root.querySelector(".item")!;
    expect(row.classList.contains("under")).toBe(true);
    due(0).click();
    choose("Remove date");
    expect(row.classList.contains("under")).toBe(false);
    tall.mockRestore();
  });

  it("can be set, changed and removed with the mouse, saved, and undone", () => {
    const editor = open(dated(["a"], ["b"]));
    due(0).click();
    expect(document.activeElement!.textContent).toBe("Today");
    choose("Tomorrow");
    expect(choice()).toBeNull();
    expect(document.activeElement).toBe(boxes()[0]);
    settle();
    expect(saved().items[0]!.due).toBe("2026-01-06");
    due(0).click();
    choose("Next week");
    expect(dates(editor)).toEqual(["a 2026-01-12", "b -"]);
    due(0).click();
    choose("Remove date");
    expect(dates(editor)).toEqual(["a -", "b -"]);
    key(editor, "z");
    expect(dates(editor)).toEqual(["a 2026-01-12", "b -"]);
    key(editor, "z");
    expect(labels()).toEqual(["Tomorrow", ""]);
    key(editor, "z");
    expect(dates(editor)).toEqual(["a -", "b -"]);
    expect(button("Undo").hidden).toBe(true);
    key(editor, "y");
    settle();
    expect(saved().items[0]!.due).toBe("2026-01-06");
  });

  it("Ctrl+D opens the choice, and Escape puts the cursor back", () => {
    const editor = open(dated(["abc"], ["#d"]));
    at(0, 1, 2);
    ctrlD(0);
    expect(choice()).not.toBeNull();
    expect(choice()!.textContent).not.toContain("Remove date");
    press(document.activeElement!, "Escape");
    expect(choice()).toBeNull();
    expect([document.activeElement, boxes()[0]!.selectionStart, boxes()[0]!.selectionEnd]).toEqual([boxes()[0], 1, 2]);
    expect(button("Undo").hidden).toBe(true);
    ctrlD(1);
    expect(choice()).toBeNull();
    expect(root.textContent).toContain("Only an item with a tickbox can have a date.");
    expect(dates(editor)).toEqual(["abc -", "d -"]);
  });

  it("the choice closes when someone goes on with something else", () => {
    const editor = open(dated(["a"], ["b"]));
    due(0).click();
    boxes()[1]!.focus();
    expect(choice()).toBeNull();
    due(0).click();
    due(1).click();
    expect(root.querySelectorAll(".dates")).toHaveLength(1);
    due(1).click();
    expect(choice()).toBeNull();
    type(boxes()[1]!, "!");
    due(0).click();
    key(editor, "z");
    expect(choice()).toBeNull();
    expect(texts(editor)).toEqual(["a", "b"]);
  });

  it("choosing the same day again changes nothing", () => {
    open(dated(["a", "2026-01-05"]));
    due(0).click();
    choose("Today");
    expect(button("Undo").hidden).toBe(true);
  });

  it("stay with the upper part when an item is split, or go along with all of the text", () => {
    let editor = open(dated(["*ab", "2026-01-09"]));
    at(0, 1);
    press(boxes()[0]!, "Enter");
    expect(dates(editor)).toEqual(["*a 2026-01-09", "b -"]);
    editor = open(dated(["ab", "2026-01-09"]));
    at(0, 0);
    press(boxes()[0]!, "Enter");
    expect(dates(editor)).toEqual([" -", "ab 2026-01-09"]);
    expect(labels()).toEqual(["", "Fri 9 Jan"]);
    key(editor, "z");
    expect(dates(editor)).toEqual(["ab 2026-01-09"]);
    editor = open(dated(["", "2026-01-09"]));
    at(0, 0);
    press(boxes()[0]!, "Enter");
    expect(dates(editor)).toEqual([" 2026-01-09", " -"]);
  });

  it("the upper one stays when two items are joined, or else the lower one", () => {
    const join = (...items: Parameters<typeof dated>) => {
      const editor = open(dated(...items));
      at(1, 0);
      press(boxes()[1]!, "Backspace");
      return dates(editor);
    };
    expect(join(["a", "2026-01-07"], ["b", "2026-01-09"])).toEqual(["ab 2026-01-07"]);
    expect(join(["a"], ["b", "2026-01-09"])).toEqual(["ab 2026-01-09"]);
    expect(labels()).toEqual(["Fri 9 Jan"]);
    expect(join([""], ["*b", "2026-01-09"])).toEqual(["*b 2026-01-09"]);
    expect(join(["#a"], ["b", "2026-01-09"])).toEqual(["ab -"]);
  });

  it("are not copied to new items when a list is pasted", () => {
    const editor = open(dated(["a", "2026-01-09"]));
    at(0, 1);
    paste(boxes()[0]!, "1\n2\n3");
    expect(dates(editor)).toEqual(["a1 2026-01-09", "2 -", "3 -"]);
  });

  it("stay when an item is ticked and unticked, and when it moves", () => {
    const editor = open(dated(["a", "2026-01-02"], ["b"]));
    ticks()[0]!.click();
    expect(labels()).toEqual(["Fri 2 Jan", ""]);
    ticks()[0]!.click();
    expect(labels()).toEqual(["3 days late", ""]);
    ticks()[0]!.click();
    [...root.querySelectorAll("button")].find((b) => b.textContent === "Untick all")!.click();
    expect(labels()).toEqual(["3 days late", ""]);
    press(boxes()[0]!, "ArrowDown", { altKey: true });
    expect(dates(editor)).toEqual(["b -", "a 2026-01-02"]);
  });

  it("go and come back with a deleted item", () => {
    const editor = open(dated(["a", "2026-01-09"], ["*b", "2026-01-02"]));
    root.querySelectorAll<HTMLElement>(".remove")[0]!.click();
    root.querySelector<HTMLElement>(".messages button")!.click();
    [...root.querySelectorAll("button")].find((b) => b.textContent === "Clear finished")!.click();
    type(boxes()[0]!, "!");
    // The button in the message, which now has to put the item back by itself.
    root.querySelector<HTMLElement>(".messages button")!.click();
    expect(dates(editor)).toEqual(["a! 2026-01-09", "*b 2026-01-02"]);
  });

  it("an empty item that has one is not used for something that is added", () => {
    const editor = open(dated(["a"], ["", "2026-01-09"]));
    editor.apply({ do: "add", text: "Milk" });
    expect(dates(editor)).toEqual(["a -", " 2026-01-09", "Milk -"]);
  });

  it("labels are right after midnight, without a change to save or undo", () => {
    vi.setSystemTime(new Date(2026, 0, 5, 23, 58));
    const editor = open(dated(["a", "2026-01-05"], ["b", "2026-01-06"], ["*c", "2026-01-05"]));
    vi.advanceTimersByTime(3 * 60_000);
    expect(labels()).toEqual(["Yesterday", "Today", "Mon 5 Jan"]);
    // After sleep the clock jumps, and someone clicks on the note.
    vi.setSystemTime(new Date(2026, 0, 9, 8));
    window.dispatchEvent(new Event("focus"));
    expect(labels()).toEqual(["4 days late", "3 days late", "Mon 5 Jan"]);
    settle();
    expect(actions.save).not.toHaveBeenCalled();
    expect(button("Undo").hidden).toBe(true);
    editor.close();
    vi.setSystemTime(new Date(2026, 0, 10, 8));
    window.dispatchEvent(new Event("focus"));
    expect(labels()[0]).toBe("4 days late");
  });
});

describe("the buttons at the bottom of the panel", () => {
  const press_ = (name: string) => {
    button("Look and layout").click();
    [...root.querySelectorAll<HTMLButtonElement>(".panel button")].find((b) => b.textContent === name)!.click();
  };
  const ctrlC = (editor: NoteEditor, more: KeyboardEventInit = { shiftKey: true }) => key(editor, "C", more);

  it("All settings opens Settings and closes the panel", () => {
    open();
    press_("All settings");
    expect(actions.settings).toHaveBeenCalledTimes(1);
    expect(root.querySelector(".panel")).toBeNull();
  });

  it("Copy as text copies the note and says so for a moment, without a step to undo", async () => {
    open({ locked: true });
    press_("Copy as text");
    expect(actions.copy).toHaveBeenCalledWith(
      "Today\nSaturday errands\n\n[x] Buy milk\n[ ] Call the bank\nAsk about fees",
    );
    expect(root.querySelector(".panel")).toBeNull();
    await vi.waitFor(() => expect(root.textContent).toContain("Copied"));
    vi.advanceTimersByTime(5_000);
    expect(root.textContent).not.toContain("Copied");
    expect(button("Undo").hidden).toBe(true);
    expect(actions.save).not.toHaveBeenCalled();
  });

  it("Ctrl+Shift+C does it too, and Ctrl+C is left to the browser", () => {
    const editor = open();
    expect(ctrlC(editor, {})).toBe(false);
    expect(actions.copy).not.toHaveBeenCalled();
    expect(ctrlC(editor)).toBe(true);
    expect(actions.copy).toHaveBeenCalledTimes(1);
  });

  it("says when it could not copy, and never hides that saving failed", async () => {
    const editor = open();
    editor.showSaved(false);
    actions.copy.mockRejectedValue(new Error("no"));
    ctrlC(editor);
    await vi.waitFor(() => expect(root.textContent).toContain("could not be copied"));
    actions.copy.mockResolvedValue();
    ctrlC(editor);
    await vi.waitFor(() => expect(root.textContent).toContain("Copied"));
    expect(root.textContent).not.toContain("could not be copied");
    expect(root.textContent).toContain("could not be saved");
  });

  it("does nothing on a note that was deleted or could not be opened", async () => {
    let editor = open({}, { blocked: true });
    ctrlC(editor);
    editor = open();
    button("Delete note").click();
    await vi.waitFor(() => expect(root.querySelector(".undo")).not.toBeNull());
    ctrlC(editor);
    expect(actions.copy).not.toHaveBeenCalled();
  });
});

describe("shrinking", () => {
  const label = () => root.querySelector<HTMLButtonElement>(".label")!;
  const isShrunk = () => root.classList.contains("shrunk");
  const says = () => label().getAttribute("aria-label");
  const mouse = (type: string, x: number, more: MouseEventInit = {}) =>
    label().dispatchEvent(
      new MouseEvent(type, { bubbles: true, cancelable: true, detail: 1, buttons: 1, screenX: x, screenY: 10, ...more }),
    );
  const later = () => vi.advanceTimersByTime(1000);

  it("becomes a label and opens again, with the button, a click and the keys", () => {
    const editor = open();
    button("Shrink note").click();
    expect(isShrunk()).toBe(true);
    expect(actions.shrink).toHaveBeenLastCalledWith(true);
    expect(document.activeElement).toBe(label());
    later();
    mouse("mousedown", 50);
    mouse("click", 51);
    expect(isShrunk()).toBe(false);
    expect(actions.shrink).toHaveBeenLastCalledWith(false);
    expect(key(editor, "m")).toBe(true);
    expect(isShrunk()).toBe(true);
    key(editor, "m");
    expect(isShrunk()).toBe(false);
    expect(actions.shrink).toHaveBeenCalledTimes(4);
    expect(editor.read()).toEqual(content());
  });

  it("is moved by dragging, which never opens it", () => {
    open({}, { shrunk: true });
    later();
    mouse("mousedown", 50);
    mouse("mousemove", 52);
    expect(actions.dragLabel).not.toHaveBeenCalled();
    mouse("mousemove", 60);
    mouse("mousemove", 90);
    expect(actions.dragLabel).toHaveBeenCalledTimes(1);
    // Back where it started, in case the page still hears about the end of the drag.
    mouse("click", 50);
    expect(isShrunk()).toBe(true);
    mouse("mousedown", 50);
    mouse("click", 50);
    expect(isShrunk()).toBe(false);
  });

  it("stays in its place when it is locked, and dragging it still does not open it", () => {
    open({ locked: true }, { shrunk: true });
    later();
    mouse("mousedown", 50);
    mouse("mousemove", 90);
    mouse("click", 90);
    press(label(), "ArrowLeft");
    expect(actions.dragLabel).not.toHaveBeenCalled();
    expect(actions.nudge).not.toHaveBeenCalled();
    expect(isShrunk()).toBe(true);
  });

  it("does not press anything on the note with the second click of a double click", () => {
    open({}, { shrunk: true });
    later();
    mouse("mousedown", 50);
    mouse("click", 50);
    const bin = button("Delete note");
    const click = () => bin.dispatchEvent(new MouseEvent("click", { bubbles: true, cancelable: true, detail: 2 }));
    click();
    expect(actions.save).not.toHaveBeenCalled();
    later();
    click();
    expect(actions.save).toHaveBeenCalled();
  });

  it("says its name, what is left and what is late", () => {
    vi.setSystemTime(new Date(2027, 0, 9, 10));
    const editor = open({}, { shrunk: true });
    expect(says()).toBe("Today, 1 item left. Open note");
    editor.apply({ do: "add", text: "Eggs" });
    expect(says()).toBe("Today, 2 items left. Open note");
    editor.apply({ do: "tick", index: 1, text: "Call the bank", done: true });
    editor.apply({ do: "tick", index: 3, text: "Eggs", done: true });
    expect(says()).toBe("Today, all done. Open note");
    expect(root.querySelector(".late-dot")).toBeNull();

    const due = (day: string, done = false) => ({
      title: "",
      subheading: "",
      items: [{ kind: "tick" as const, text: " Pay rent", done, due: day }],
    });
    open(due("2027-01-08"), { shrunk: true });
    expect(says()).toBe("Pay rent, something is late, 1 item left. Open note");
    expect(root.querySelector(".late-dot")).not.toBeNull();
    for (const part of [due("2027-01-09"), due("2027-01-08", true)]) {
      open(part, { shrunk: true });
      expect(root.querySelector(".late-dot")).toBeNull();
    }
    open({ title: "", subheading: "", items: [] }, { shrunk: true });
    expect(says()).toBe("Empty note. Open note");
  });

  it("turns red at midnight without anyone touching it", () => {
    vi.setSystemTime(new Date(2027, 0, 9, 23, 58));
    open({ items: [{ kind: "tick", text: "Pay rent", done: false, due: "2027-01-09" }] }, { shrunk: true });
    expect(root.querySelector(".late-dot")).toBeNull();
    vi.advanceTimersByTime(5 * 60_000);
    expect(root.querySelector(".late-dot")).not.toBeNull();
  });

  it("puts the cursor back where it was", () => {
    const editor = open();
    boxes()[1]!.focus();
    boxes()[1]!.setSelectionRange(3, 5);
    key(editor, "m");
    key(editor, "m");
    expect(document.activeElement).toBe(boxes()[1]);
    expect([boxes()[1]!.selectionStart, boxes()[1]!.selectionEnd]).toEqual([3, 5]);
  });

  it("does not undo or copy what nobody can see", () => {
    const editor = open();
    type(boxes()[1]!, "!");
    key(editor, "m");
    expect(key(editor, "z")).toBe(false);
    expect(key(editor, "c", { shiftKey: true })).toBe(false);
    key(editor, "m");
    expect(texts(editor)[1]).toContain("!");
    key(editor, "z");
    expect(texts(editor)[1]).toBe("Call the bank");
  });

  it("opens by itself when there is a message about the notes", () => {
    open({}, { shrunk: true, notice: "Your notes file was damaged." });
    expect(isShrunk()).toBe(false);
    expect(actions.shrink).toHaveBeenLastCalledWith(false);
  });

  it("says so when it could not be saved", () => {
    const editor = open({}, { shrunk: true });
    editor.showSaved(false);
    expect(label().textContent).toContain("Not saved");
    editor.showSaved(true);
    expect(label().textContent).not.toContain("Not saved");
  });

  it("does nothing on a note that was just deleted", async () => {
    const editor = open();
    button("Delete note").click();
    await vi.advanceTimersByTimeAsync(100);
    key(editor, "m");
    expect(actions.shrink).not.toHaveBeenCalled();
  });
});

describe("the tip on the first note", () => {
  const tip = () => root.querySelector('[data-kind="tip"]');

  it("names the keys that are set, until it is closed", () => {
    const editor = open({}, { tip: "Control+Shift+KeyK" });
    expect(tip()!.textContent).toBe("Press Ctrl + Shift + K in any app to find something or add an item.");
    settle();
    expect(tip()).not.toBeNull();
    button("Dismiss").click();
    expect(tip()).toBeNull();
    expect(editor.read()).toEqual(content());
    expect(actions.save).not.toHaveBeenCalled();
  });

  it("is on no other note", () => {
    open();
    expect(tip()).toBeNull();
  });
});

describe("a see-through note", () => {
  const page = document.documentElement;
  const slider = () => root.querySelector<HTMLInputElement>('.panel [aria-label="Opacity of the background"]')!;
  const slide = (to: number) => {
    slider().value = String(to);
    slider().dispatchEvent(new Event("input", { bubbles: true }));
  };

  it("is solid until the slider is moved, and says so to the app only when that changes", () => {
    const editor = open();
    expect(page.classList.contains("faded")).toBe(false);
    button("Look and layout").click();
    expect([slider().value, slider().min, slider().max]).toEqual(["100", "0", "100"]);
    slide(90);
    slide(80);
    expect(slider().nextElementSibling!.textContent).toBe("80%");
    expect(page.classList.contains("faded")).toBe(true);
    expect(page.style.getPropertyValue("--solid")).toBe("80%");
    expect(editor.read().style.solid).toBe(80);
    expect(actions.seeThrough).toHaveBeenCalledTimes(1);
    slide(100);
    expect(page.classList.contains("faded")).toBe(false);
    expect(page.style.getPropertyValue("--soft-share")).toBe("72%");
    expect(actions.seeThrough).toHaveBeenCalledTimes(2);
  });

  it("shows the text size compared with the normal one", () => {
    const editor = open();
    button("Look and layout").click();
    const size = root.querySelector<HTMLInputElement>('.panel [aria-label="Text size"]')!;
    const seen = ["10", "15", "32"].map((value) => {
      size.value = value;
      size.dispatchEvent(new Event("input", { bubbles: true }));
      return size.nextElementSibling!.textContent;
    });
    expect(seen).toEqual(["67%", "100%", "213%"]);
    expect(size.getAttribute("aria-valuetext")).toBe("213%");
    expect(editor.read().style.fontSize).toBe(32);
  });

  it("can fade completely, and the panel stays to bring it back", () => {
    const editor = open();
    button("Look and layout").click();
    slide(0);
    expect(page.style.getPropertyValue("--solid")).toBe("0%");
    expect(slider().nextElementSibling!.textContent).toBe("0%");
    expect(editor.read().style.solid).toBe(0);
    slide(100);
    expect(page.classList.contains("faded")).toBe(false);
  });

  it("has grey text that can be read on any wallpaper down to 75%", () => {
    for (const [name, hex] of COLOURS) {
      for (const solid of [99, 90, 75]) {
        const grey = mix(inkFor(hex), hex, softShare(hex, solid) / 100);
        for (const wall of ["#000000", "#ffffff", "#808080"]) {
          expect(contrast(grey, mix(hex, wall, solid / 100)), `${name} at ${solid}`).toBeGreaterThanOrEqual(4.5);
        }
      }
      expect(softShare(hex, 0), name).toBe(100);
    }
  });
});
