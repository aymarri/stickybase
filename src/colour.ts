const DARK = "#241f14";
const LIGHT = "#fbf9f3";

/** Relative luminance, as defined by WCAG. */
function luminance(hex: string): number {
  const [r, g, b] = [1, 3, 5].map((at) => {
    const v = parseInt(hex.slice(at, at + 2), 16) / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  }) as [number, number, number];
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string): number {
  const [x, y] = [luminance(a), luminance(b)];
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
}

/** Dark or light text, whichever is easier to read on this background. */
export function inkFor(background: string): string {
  return contrast(background, DARK) >= contrast(background, LIGHT) ? DARK : LIGHT;
}

/** The usual share of the text's colour in grey text, in percent. */
export const SOFT = 72;
/** The lowest contrast at which ordinary text counts as readable (WCAG AA). */
const READABLE = 4.5;
/** Every wallpaper is somewhere in between. */
const WALLS = ["#000000", "#ffffff"];

/** `share` of one colour over another, from 0 to 1. */
export function mix(over: string, under: string, share: number): string {
  const part = (hex: string, at: number) => parseInt(hex.slice(at, at + 2), 16);
  const both = [1, 3, 5].map((at) => Math.round(part(over, at) * share + part(under, at) * (1 - share)));
  return `#${both.map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}

/**
 * How much of the text's colour is in the grey text of a note that is not solid, in percent.
 * Grey text gets closer to the other text as the background fades, so that it stays readable
 * for as long as it can.
 */
export function softShare(background: string, solid: number): number {
  if (solid >= 100) return SOFT;
  const ink = inkFor(background);
  const papers = WALLS.map((wall) => mix(background, wall, solid / 100));
  let soft = SOFT;
  while (soft < 100 && papers.some((paper) => contrast(mix(ink, background, soft / 100), paper) < READABLE)) soft += 1;
  return soft;
}
