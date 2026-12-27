/**
 * Where text is inside a text box. The browser doesn't say, so this lays out the same text
 * in the same way in an element where it does.
 */

const COPIED = [
  "font", "letterSpacing", "wordSpacing", "lineHeight", "textIndent", "textTransform",
  "tabSize", "direction", "fontKerning", "fontFeatureSettings",
] as const;

interface Layout {
  text: Text;
  lineHeight: number;
}

function measure<T>(box: HTMLTextAreaElement, use: (layout: Layout) => T): T {
  const style = getComputedStyle(box);
  const at = box.getBoundingClientRect();
  const copy = document.createElement("div");
  for (const name of COPIED) copy.style[name] = style[name];
  Object.assign(copy.style, {
    position: "fixed",
    left: `${at.left}px`,
    top: `${at.top}px`,
    width: `${box.clientWidth}px`,
    visibility: "hidden",
    whiteSpace: "pre-wrap",
    overflowWrap: "break-word",
  });
  // Something must follow a line break at the end, or that last line has no place.
  const text = document.createTextNode(`${box.value}\u200b`);
  copy.append(text);
  document.body.append(copy);
  try {
    return use({ text, lineHeight: parseFloat(style.lineHeight) || at.height });
  } finally {
    copy.remove();
  }
}

/** The start of a character, in the window. */
function placeOf(text: Text, index: number): DOMRect | undefined {
  const range = document.createRange();
  range.setStart(text, index);
  range.setEnd(text, Math.min(index + 1, text.length));
  const rects = range.getClientRects();
  // A character at the start of a wrapped line can also have an empty place on the line before.
  return rects[rects.length - 1];
}

export interface Caret {
  x: number;
  first: boolean;
  last: boolean;
  /**
   * Set where a line wraps: how far across the end of the line before is. That end and the
   * start of the next line are the same place in the text.
   */
  wrap?: number;
}

/**
 * How far across the cursor is, and if it is on the first or the last line.
 * `atEnd` says that it is at the end of its line, where there can be two answers.
 */
export function caretOf(box: HTMLTextAreaElement, index: number, atEnd: boolean): Caret {
  return measure(box, ({ text, lineHeight }) => {
    const here = placeOf(text, index);
    const start = placeOf(text, 0);
    const end = placeOf(text, text.length - 1);
    if (!here || !start || !end) return { x: 0, first: true, last: true };
    const sameLine = (a: DOMRect, b: DOMRect) => Math.abs(a.top - b.top) < lineHeight / 2;
    const before = index > 0 && box.value[index - 1] !== "\n" ? placeOf(text, index - 1) : undefined;
    const wrap = before && !sameLine(before, here) ? before.right : undefined;
    if (before && wrap !== undefined && atEnd)
      return { x: wrap, first: sameLine(before, start), last: sameLine(before, end) };
    return { x: here.left, first: sameLine(here, start), last: sameLine(here, end), wrap };
  });
}

/** The place on the first or last line that is nearest to `x`. */
export function indexAt(box: HTMLTextAreaElement, line: "first" | "last", x: number): number {
  return measure(box, ({ text, lineHeight }) => {
    // Positions between whole characters, so that the cursor never ends up inside an emoji.
    const stops = [...new Intl.Segmenter().segment(box.value)].map((part) => part.index);
    stops.push(box.value.length);
    if (line === "last") stops.reverse();
    let line0: number | undefined;
    let best = 0;
    let distance = Infinity;
    for (const index of stops) {
      const place = placeOf(text, index);
      if (!place) continue;
      line0 ??= place.top;
      if (Math.abs(place.top - line0) > lineHeight / 2) break;
      const off = Math.abs(place.left - x);
      if (off < distance) [best, distance] = [index, off];
    }
    return best;
  });
}

/** If this point in the window is on the text from `start` to `end`. */
export function isOn(box: HTMLTextAreaElement, start: number, end: number, x: number, y: number): boolean {
  return measure(box, ({ text }) => {
    const range = document.createRange();
    range.setStart(text, start);
    range.setEnd(text, end);
    return [...range.getClientRects()].some((r) => x >= r.left && x <= r.right && y >= r.top && y <= r.bottom);
  });
}
