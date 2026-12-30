import { el, icon } from "./dom";
import { BUNDLED_FONTS, COLOURS, type Style } from "./model";

/** The text size of a new note, which is 100%. Also in src-tauri/src/notes/mod.rs. */
const NORMAL_SIZE = 15;

/** The choices for colour, font, text size and the opacity of the background. */
export function lookFields(
  { background, font: fontName, fontSize, solid: howSolid }: Style,
  changed: (style: Style) => void,
  installedFonts: () => Promise<string[]>,
): HTMLElement[] {
  let style: Style = { background, font: fontName, fontSize, solid: howSolid };
  const update = (part: Partial<Style>) => {
    style = { ...style, ...part };
    swatches.forEach((s) => s.setAttribute("aria-pressed", String(s.dataset.hex === style.background)));
    custom.value = style.background;
    changed(style);
  };

  const swatches = COLOURS.map(([name, hex]) => {
    const swatch = el("button", {
      type: "button",
      class: "swatch",
      title: name,
      "aria-label": name,
      "aria-pressed": String(hex === style.background),
      "data-hex": hex,
      click: () => update({ background: hex }),
    });
    swatch.style.background = hex;
    return swatch;
  });
  const custom = el("input", {
    type: "color",
    title: "Custom colour",
    "aria-label": "Custom colour",
    input: () => update({ background: custom.value }),
  });
  custom.value = style.background;

  const option = (name: string) => el("option", { value: name }, name);
  const own = el("optgroup", { label: "Included" }, ...BUNDLED_FONTS.map(option));
  const installed = el("optgroup", { label: "On this computer" });
  // The current font must be in the list before the installed ones have loaded.
  if (!BUNDLED_FONTS.includes(style.font)) installed.append(option(style.font));
  const font = el(
    "select",
    { "aria-label": "Font", change: () => update({ font: font.value }) },
    own,
    installed,
  );
  font.value = style.font;
  void installedFonts().then((names) => {
    const all = new Set(names.filter((name) => !BUNDLED_FONTS.includes(name)));
    if (!BUNDLED_FONTS.includes(style.font)) all.add(style.font);
    installed.replaceChildren(...[...all].map(option));
    font.value = style.font;
  });

  const size = slider("Text size", 10, 32, style.fontSize, {
    percent: (value) => (value / NORMAL_SIZE) * 100,
    changed: (fontSize) => update({ fontSize }),
  });
  const solid = slider("Opacity of the background", 0, 100, style.solid, {
    title: "To the left, your wallpaper shows through",
    changed: (solid) => update({ solid }),
  });

  return [
    el("div", { class: "swatches" }, ...swatches, custom),
    el("label", { class: "field" }, el("span", {}, "Font"), font),
    el("label", { class: "field" }, el("span", {}, "Size"), size),
    el("label", { class: "field" }, el("span", {}, "Opacity"), solid),
  ];
}

/** A slider with its percentage beside it. */
function slider(
  name: string,
  min: number,
  max: number,
  start: number,
  { title = "", percent = (value: number) => value, changed }: {
    title?: string;
    percent?: (value: number) => number;
    changed: (value: number) => void;
  },
): HTMLElement {
  const shown = el("span", { class: "percent", "aria-hidden": "true" });
  const show = () => {
    shown.textContent = `${Math.round(percent(Number(input.value)))}%`;
    input.setAttribute("aria-valuetext", shown.textContent);
  };
  const input = el("input", {
    type: "range",
    min: String(min),
    max: String(max),
    step: "1",
    "aria-label": name,
    title,
    input: () => {
      show();
      changed(Number(input.value));
    },
  });
  input.value = String(start);
  show();
  return el("span", { class: "with-percent" }, input, shown);
}

/** Which headings to show, how the note looks, what happens to finished items, and more to do. */
export function stylePanel(
  style: Style,
  changed: (style: Style) => void,
  installedFonts: () => Promise<string[]>,
  close: () => void,
  headings: HTMLElement[],
  finished: HTMLElement,
  buttons: HTMLElement[],
): HTMLElement {
  return el(
    "section",
    {
      class: "panel",
      "aria-label": "Look and layout",
      keydown: (e: KeyboardEvent) => {
        if (e.key === "Escape") close();
      },
    },
    el(
      "button",
      { type: "button", class: "done", title: "Close", "aria-label": "Close look and layout", click: close },
      icon("close"),
    ),
    // First, so that it is in view on a short note too.
    el(
      "div",
      { class: "field", role: "group", "aria-label": "Show" },
      el("span", {}, "Show"),
      el("div", { class: "headings" }, ...headings),
    ),
    ...lookFields(style, changed, installedFonts),
    finished,
    el("div", { class: "buttons" }, ...buttons),
  );
}
