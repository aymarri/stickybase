export type Kind = "tick" | "text";

export interface Item {
  kind: Kind;
  text: string;
  done: boolean;
  /** The day it is due, like "2026-01-09". Only an item with a tickbox can have one. */
  due?: string;
}

export interface Style {
  background: string;
  font: string;
  fontSize: number;
  /** How much of the background can be seen, in percent. The text never fades. */
  solid: number;
}

export interface Content {
  title: string;
  subheading: string;
  /** Hidden headings keep their text. */
  hideTitle: boolean;
  hideSubheading: boolean;
  items: Item[];
  /** Ticked items move below the others. */
  finishedLast: boolean;
  style: Style;
  locked: boolean;
}

export interface NoteView {
  content: Content;
  notice: string | null;
  blocked: boolean;
  /** It is a small label now. */
  shrunk: boolean;
  /** The keys that open "Find or add". Only the very first note ever has this. */
  tip: string | null;
  /** Goes back to the app with every save, which ignores what was typed before a copy came back. */
  generation: number;
}

/** What to call a note in one line: its title, or else the first thing on it. */
export function nameOf({ title, subheading, items }: Pick<Content, "title" | "subheading" | "items">): string {
  const texts = [title, subheading, ...items.map((item) => item.text)];
  return texts.find((text) => text.trim())?.trim() ?? "";
}

/** An item as another window saw it. It may have moved since, so the text comes along. */
export interface At {
  index: number;
  text: string;
}

/** Why a note did not do that. The names match `Problem` in src-tauri/src/find.rs. */
export type Problem = "note-gone" | "item-gone" | "busy" | "full";

/** What "Find or add" or a phone can ask a note to do. The names match `Change` in src-tauri/src/find.rs. */
export type Change =
  | ({ do: "tick"; done: boolean } & At)
  | { do: "add"; text: string; id?: string }
  | ({ do: "delete"; done: boolean; id: string } & At);

// The app cuts off anything over these limits, so a note must not show more than this.
export const MAX_ITEMS = 2000;
export const MAX_TEXT = 20_000;

export const BUNDLED_FONTS = ["Nunito", "Lora", "Patrick Hand", "JetBrains Mono"];

export const COLOURS: [name: string, hex: string][] = [
  ["Yellow", "#ffe27a"],
  ["Peach", "#ffc6a0"],
  ["Pink", "#f9b7cf"],
  ["Lilac", "#d3c1f5"],
  ["Blue", "#a9d5f7"],
  ["Mint", "#b5e3bd"],
  ["Paper", "#f7f3e8"],
  ["Slate", "#2e3440"],
];
