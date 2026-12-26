import { el, icon } from "./dom";
import { BUNDLED_FONTS, COLOURS, type Style } from "./model";

/** Which headings to show, colour, font and text size. */
export function stylePanel(
  style: Style,
  changed: (style: Style) => void,
  installedFonts: () => Promise<string[]>,
  close: () => void,
  headings: HTMLElement[],
): HTMLElement {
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

  const size = el("input", {
    type: "range",
    min: "10",
    max: "32",
    step: "1",
    "aria-label": "Text size",
    input: () => update({ fontSize: Number(size.value) }),
  });
  size.value = String(style.fontSize);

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
    el("div", { class: "swatches" }, ...swatches, custom),
    el("label", { class: "field" }, el("span", {}, "Font"), font),
    el("label", { class: "field" }, el("span", {}, "Size"), size),
  );
}
