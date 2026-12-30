type Props = Partial<Record<string, string | boolean | ((e: never) => void)>>;

/** Creates an element. Text is always set as text, never as HTML. */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  props: Props = {},
  ...children: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  for (const [key, value] of Object.entries(props)) {
    if (typeof value === "function") node.addEventListener(key, value as EventListener);
    else if (typeof value === "boolean") node.toggleAttribute(key, value);
    else if (value !== undefined) node.setAttribute(key, value);
  }
  node.append(...children);
  return node;
}

const ICONS = {
  plus: "M12 5v14M5 12h14",
  style: "M12 4a8 8 0 1 0 0 16c1.6 0 2-1 1.6-2.1-.5-1.4.3-2.4 1.7-2.4H17a3 3 0 0 0 3-3C20 7.6 16.4 4 12 4zM8 11h.01M12 8h.01M16 11h.01",
  unlocked: "M6 11h12v9H6zM9 11V7a3 3 0 0 1 5.8-1",
  locked: "M6 11h12v9H6zM9 11V7a3 3 0 0 1 6 0v4",
  bin: "M5 7h14M10 7V4h4v3M7 7l1 13h8l1-13",
  shrink: "M5 19l6-6M6.5 13H11v4.5M19 5l-6 6M17.5 11H13V6.5",
  check: "M5 12.5l4.5 4.5L19 7.5",
  close: "M7 7l10 10M17 7 7 17",
  undo: "M8 5 4 9l4 4M4 9h10a5 5 0 0 1 0 10h-3",
  redo: "M16 5l4 4-4 4M20 9H10a5 5 0 0 0 0 10h3",
  link: "M14 5h5v5M19 5l-8 8M10 6H6v12h12v-4",
  calendar: "M5 7h14v12H5zM5 11h14M9 4v4M15 4v4",
  hide: "M4 4l16 16M9.9 5.8A9.6 9.6 0 0 1 12 5.5c5 0 8 4.3 9 6.5a14 14 0 0 1-2.6 3.6M6.3 7.6A14 14 0 0 0 3 12c1 2.2 4 6.5 9 6.5a9.3 9.3 0 0 0 4.2-1M10 10a2.8 2.8 0 0 0 4 4",
  grip: "M9 6h.01M15 6h.01M9 12h.01M15 12h.01M9 18h.01M15 18h.01",
};

export function icon(name: keyof typeof ICONS): SVGSVGElement {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  svg.setAttribute("viewBox", "0 0 24 24");
  svg.setAttribute("aria-hidden", "true");
  const path = document.createElementNS(ns, "path");
  path.setAttribute("d", ICONS[name]);
  svg.append(path);
  return svg;
}

/** Makes text boxes as tall as their text. Together, so that a long note stays quick. */
export function fit(...boxes: HTMLTextAreaElement[]): void {
  // While they have no height there is nothing to scroll, which would move the page to its top.
  const page = boxes[0]?.closest(".body");
  const scrolled = page?.scrollTop ?? 0;
  for (const box of boxes) box.style.height = "0";
  const heights = boxes.map((box) => box.scrollHeight);
  boxes.forEach((box, i) => (box.style.height = `${heights[i]}px`));
  if (page && page.scrollTop !== scrolled) page.scrollTop = scrolled;
}
