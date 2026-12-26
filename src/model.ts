export type Kind = "tick" | "text";

export interface Item {
  kind: Kind;
  text: string;
  done: boolean;
}

export interface Style {
  background: string;
  font: string;
  fontSize: number;
}

export interface Content {
  title: string;
  subheading: string;
  /** Hidden headings keep their text. */
  hideTitle: boolean;
  hideSubheading: boolean;
  items: Item[];
  style: Style;
  locked: boolean;
}

export interface NoteView {
  content: Content;
  notice: string | null;
  blocked: boolean;
}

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
