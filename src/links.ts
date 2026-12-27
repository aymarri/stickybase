export interface Link {
  start: number;
  end: number;
  /** The full address, as the browser will get it. */
  address: string;
}

const LINK = /(?<![\p{L}\p{N}@/\\.-])(?:https?:\/\/|www\.)[^\s<>"]+/giu;
const CLOSING: Record<string, string> = { ")": "(", "]": "[", "}": "{" };

/** Web addresses in a text. Only http, https and names that start with "www.". */
export function linksIn(text: string): Link[] {
  // Most items have none, and this runs for every key press.
  if (!/www\.|https?:/i.test(text)) return [];
  return [...text.matchAll(LINK)].flatMap((match) => {
    const found = withoutPunctuation(match[0]);
    const address = addressOf(found);
    return address ? [{ start: match.index, end: match.index + found.length, address }] : [];
  });
}

/** Leaves out what belongs to the sentence and not to the address. */
function withoutPunctuation(found: string): string {
  for (;;) {
    const last = found.at(-1) ?? "";
    const open = CLOSING[last];
    // Addresses can have brackets of their own, such as "/wiki/Note_(paper)".
    const alone = open !== undefined && found.split(last).length > found.split(open).length;
    if (!alone && !/[.,;:!?'’”»…*]/.test(last)) return found;
    found = found.slice(0, -1);
  }
}

/**
 * Checked and written out by the browser's own rules. Names with letters from other alphabets
 * come out as "xn--…", so a lookalike of a known site can be told apart.
 * `open_link` in src-tauri/src/commands.rs checks the same things again.
 */
function addressOf(found: string): string | undefined {
  try {
    const url = new URL(/^www\./i.test(found) ? `https://${found}` : found);
    const name = url.hostname;
    if (url.username || url.password || !name || /^www\.?$/i.test(name)) return undefined;
    return url.href;
  } catch {
    return undefined;
  }
}
