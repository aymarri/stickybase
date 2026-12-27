// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from "vitest";
import { FindPage, type FindActions, type Found } from "./find-page";
import type { Item } from "./model";

const item = (text: string, done = false, kind: Item["kind"] = "tick"): Item => ({ kind, text, done });
const found = (part: Partial<Found> = {}): Found => ({
  notes: [
    { id: 1, name: "Today", title: "Today", subheading: "", background: "#ffe27a", items: [item("Buy milk"), item("Call the bank", true)] },
    { id: 3, name: "Lisbon", title: "Lisbon", subheading: "Milk run", background: "#2e3440", items: [item("Pack <b>milk</b>", false, "text")] },
  ],
  addTo: 3,
  blocked: false,
  ...part,
});

let root: HTMLElement;
let page: FindPage;
let actions: { [K in keyof FindActions]: ReturnType<typeof vi.fn<FindActions[K]>> };
const text = () => root.querySelector<HTMLInputElement>("#add-text")!;
const note = () => root.querySelector("select")!;
const said = () => root.querySelector(".said")!.textContent;
const rows = () => [...root.querySelectorAll(".results li")].map((row) => row.textContent);
const search = (query: string) => {
  const box = root.querySelector<HTMLInputElement>("#find-text")!;
  box.value = query;
  box.dispatchEvent(new Event("input"));
};
const enter = () => root.querySelector("form")!.requestSubmit();

beforeEach(async () => {
  document.body.innerHTML = "<main></main>";
  root = document.querySelector("main")!;
  actions = {
    load: vi.fn<FindActions["load"]>().mockResolvedValue(found()),
    tick: vi.fn<FindActions["tick"]>().mockResolvedValue(),
    add: vi.fn<FindActions["add"]>().mockResolvedValue(3),
    go: vi.fn<FindActions["go"]>().mockResolvedValue(),
    close: vi.fn(),
  };
  page = new FindPage(root, actions);
  await page.refresh();
});

it("shows what it found, grouped by note, as text and not as HTML", () => {
  expect(rows()).toEqual([]);
  search("MILK");
  expect(rows()).toEqual(["Buy milk", "Pack <b>milk</b>"]);
  expect([...root.querySelectorAll(".results h2")].map((h) => h.textContent)).toEqual(["Today", "Lisbon"]);
  expect(root.querySelector(".results b")).toBeNull();
  expect(root.textContent).toContain("2 items in 2 notes.");
  search("nothing like this");
  expect(root.textContent).toContain("Nothing found.");
});

it("finds a note by its title or subheading, also without an item", () => {
  search("today");
  expect(rows()).toEqual([]);
  expect(root.querySelector(".results h2")!.textContent).toBe("Today");
  search("run");
  expect(root.querySelector(".results section")!.textContent).toContain("Milk run");
});

it("ticks an item, and keeps the keyboard there when the list is made again", async () => {
  search("milk");
  const box = root.querySelector<HTMLInputElement>(".results input")!;
  box.focus();
  box.click();
  expect(actions.tick).toHaveBeenCalledWith(1, { index: 0, text: "Buy milk" }, true);
  await vi.waitFor(() => expect(actions.load).toHaveBeenCalledTimes(2));
  await vi.waitFor(() => expect(root.contains(box)).toBe(false));
  expect((document.activeElement as HTMLElement).dataset.key).toBe("1-0");
});

it("says why a tick did not work, and shows how things really are", async () => {
  actions.tick.mockRejectedValue("That item has changed or is gone.");
  search("milk");
  root.querySelector<HTMLInputElement>(".results input")!.click();
  await vi.waitFor(() => expect(said()).toBe("That item has changed or is gone."));
  await vi.waitFor(() => expect(root.querySelector<HTMLInputElement>(".results input")!.checked).toBe(false));
});

it("adds to the note that was used last, and is ready for the next one", async () => {
  expect(note().selectedOptions[0]!.textContent).toBe("Lisbon");
  text().value = "  Sun cream ";
  enter();
  expect(actions.add).toHaveBeenCalledWith(3, "Sun cream");
  await vi.waitFor(() => expect(said()).toBe("Added to Lisbon."));
  expect(text().value).toBe("");
});

it("keeps the text when it could not be added", async () => {
  actions.add.mockRejectedValue("This note is full.");
  text().value = "Sun cream";
  enter();
  await vi.waitFor(() => expect(said()).toBe("This note is full."));
  expect(text().value).toBe("Sun cream");
});

it("does nothing without text", () => {
  text().value = "   ";
  enter();
  expect(actions.add).not.toHaveBeenCalled();
});

it("can make a new note, also when there are none", async () => {
  actions.load.mockResolvedValue(found({ notes: [], addTo: 9 }));
  await page.refresh();
  expect(note().selectedOptions[0]!.textContent).toBe("A new note");
  text().value = "First";
  enter();
  expect(actions.add).toHaveBeenCalledWith(null, "First");
  await vi.waitFor(() => expect(said()).toBe("Added to a new note."));
});

it("keeps the note that was picked while other notes change", async () => {
  note().value = "1";
  note().dispatchEvent(new Event("change"));
  await page.refresh();
  expect(note().value).toBe("1");
});

it("goes to a note or to one item", () => {
  search("bank");
  root.querySelector<HTMLButtonElement>(".results header button")!.click();
  expect(actions.go).toHaveBeenCalledWith(1, null);
  root.querySelector<HTMLButtonElement>(".results .text")!.click();
  expect(actions.go).toHaveBeenLastCalledWith(1, { index: 1, text: "Call the bank" });
});

it("shows a long item from where the word is", () => {
  const long = `${"word ".repeat(200)}needle ${"word ".repeat(200)}`;
  actions.load.mockResolvedValue(found({ notes: [{ ...found().notes[0]!, items: [item(long)] }] }));
  return page.refresh().then(() => {
    search("needle");
    expect(rows()[0]).toMatch(/^… .*needle.* …$/);
    expect(root.querySelector("mark")!.textContent).toBe("needle");
    expect(rows()[0]!.length).toBeLessThan(260);
  });
});

it("shows at most 200 items and says so", async () => {
  const many = Array.from({ length: 500 }, (_, i) => item(`Milk ${i}`));
  actions.load.mockResolvedValue(found({ notes: [{ ...found().notes[0]!, items: many }] }));
  await page.refresh();
  search("milk");
  expect(rows()).toHaveLength(200);
  expect(root.textContent).toContain("500 items in 1 note. These are the first 200.");
});

it("Escape closes it, but not while a word is being composed", () => {
  page.onKey(new KeyboardEvent("keydown", { key: "Escape", isComposing: true }));
  expect(actions.close).not.toHaveBeenCalled();
  page.onKey(new KeyboardEvent("keydown", { key: "Escape" }));
  expect(actions.close).toHaveBeenCalled();
});

it("starts empty when it opens again, with the same note", () => {
  text().value = "half";
  note().value = "1";
  note().dispatchEvent(new Event("change"));
  search("milk");
  page.reset();
  expect(text().value).toBe("");
  expect(rows()).toEqual([]);
  expect(note().value).toBe("1");
});

it("can't be used when the notes could not be opened", async () => {
  actions.load.mockResolvedValue(found({ notes: [], blocked: true }));
  await page.refresh();
  expect(text().disabled).toBe(true);
  expect(said()).toContain("could not be opened");
});
