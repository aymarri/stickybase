import { expect, it } from "vitest";
import type { Content, Item } from "./model";
import { plainText } from "./plain-text";

const item = (text: string, more: Partial<Item> = {}): Item => ({ kind: "tick", text, done: false, ...more });
const note = (part: Partial<Content>): Content => ({
  title: "Today",
  subheading: "Saturday errands",
  hideTitle: false,
  hideSubheading: false,
  items: [
    item("Buy milk", { done: true }),
    item("Return library books", { due: "2026-01-09" }),
    item("Library shuts at 7", { kind: "text" }),
  ],
  finishedLast: false,
  style: { background: "#ffe27a", font: "Nunito", fontSize: 15, solid: 100 },
  locked: false,
  ...part,
});

it("writes headings, a blank line and the items, with the real date", () => {
  expect(plainText(note({}))).toBe(
    ["Today", "Saturday errands", "", "[x] Buy milk", "[ ] Return library books (due Fri 9 Jan 2026)", "Library shuts at 7"].join("\n"),
  );
});

it("leaves out what is hidden or empty, and the blank line when nothing is above it", () => {
  expect(plainText(note({ hideSubheading: true, items: [item("a"), item(" "), item("", { due: "2026-01-09" })] }))).toBe(
    "Today\n\n[ ] a",
  );
  expect(plainText(note({ hideTitle: true, subheading: " ", items: [item("a")] }))).toBe("[ ] a");
  expect(plainText(note({ items: [item("")] }))).toBe("Today\nSaturday errands");
  expect(plainText(note({ hideTitle: true, hideSubheading: true, items: [] }))).toBe("");
});

it("keeps an item of several lines together", () => {
  const items = [item("one\ntwo\n\nthree\n", { due: "2026-01-09" }), item("four\nfive", { kind: "text" }), item("six")];
  expect(plainText(note({ hideTitle: true, hideSubheading: true, items }))).toBe(
    "[ ] one\n    two\n\n    three (due Fri 9 Jan 2026)\nfour\n    five\n[ ] six",
  );
});

it("changes no letters", () => {
  const text = "Café 日本 👩‍👧 <b>&amp;";
  expect(plainText(note({ title: text, items: [item(text)] }))).toContain(`[ ] ${text}`);
});
