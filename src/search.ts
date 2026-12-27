/** A text without capitals and accents, and where each of its letters came from. */
interface Folded {
  text: string;
  from: number[];
}

/** Many notes stay the same while someone types, so this is worth remembering. */
const known = new Map<string, Folded>();

function fold(text: string): Folded {
  const old = known.get(text);
  if (old) return old;
  const folded: Folded = { text: "", from: [] };
  let at = 0;
  for (const letter of text) {
    // "É" is an "E" with a mark after it here, and the mark is left out.
    const plain = letter.normalize("NFKD").replace(/\p{M}/gu, "").toLowerCase();
    folded.text += plain;
    for (let i = 0; i < plain.length; i++) folded.from.push(at);
    at += letter.length;
  }
  folded.from.push(at);
  if (known.size > 20_000) known.clear();
  known.set(text, folded);
  return folded;
}

/** The words to look for. */
export function wordsOf(query: string): string[] {
  return [...new Set(fold(query).text.split(/\s+/).filter(Boolean))];
}

export type Part = [start: number, end: number];

/** Where the words are in a text, in order. Undefined when one of them is missing. */
export function match(text: string, words: string[]): Part[] | undefined {
  const folded = fold(text);
  if (!words.every((word) => folded.text.includes(word))) return undefined;
  const parts: Part[] = [];
  for (const word of words)
    for (let at = folded.text.indexOf(word); at >= 0; at = folded.text.indexOf(word, at + word.length)) {
      const end = folded.from[at + word.length]!;
      // Marks after the last letter belong to it.
      parts.push([folded.from[at]!, end + (/^\p{M}+/u.exec(text.slice(end))?.[0].length ?? 0)]);
    }
  parts.sort((a, b) => a[0] - b[0]);
  const joined: Part[] = [];
  for (const [start, end] of parts) {
    const last = joined.at(-1);
    if (last && start <= last[1]) last[1] = Math.max(last[1], end);
    else joined.push([start, end]);
  }
  return joined;
}
