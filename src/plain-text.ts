import { plainDay } from "./dates";
import type { Content, Item } from "./model";

/** A note as plain text. It is read later, so dates are real dates and never "Tomorrow". */
export function plainText({ title, subheading, hideTitle, hideSubheading, items }: Content): string {
  const headings = [hideTitle ? "" : title, hideSubheading ? "" : subheading].map((text) => text.trim());
  const parts = [headings.filter(Boolean), items.filter((item) => item.text.trim()).map(lineOf)];
  return parts.filter((lines) => lines.length).map((lines) => lines.join("\n")).join("\n\n");
}

function lineOf({ kind, text, done, due }: Item): string {
  const box = kind === "text" ? "" : done ? "[x] " : "[ ] ";
  // The other lines are indented, so that it still looks like one item.
  const lines = text.trimEnd().replace(/\n(?=[^\n])/g, "\n    ");
  return `${box}${lines}${due ? ` (due ${plainDay(due)})` : ""}`;
}
