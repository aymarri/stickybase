/** What people press together with a letter. */
export const COMMAND = /Mac/.test(navigator.userAgent) ? "Cmd" : "Ctrl";

/**
 * The Latin letter of a key, in small letters. A Russian, Greek or Arabic keyboard gives its
 * own letter here, but its shortcuts are still on the keys where the Latin letters would be.
 */
export function letterOf(e: KeyboardEvent): string {
  if (/^[a-z]$/i.test(e.key)) return e.key.toLowerCase();
  const isOther = e.key.length === 1 && /\p{L}/u.test(e.key);
  return isOther && /^Key[A-Z]$/.test(e.code) ? e.code.slice(3).toLowerCase() : "";
}

/** Keys that would make the web view act like a browser: reload, print, find, save and so on. */
export function isBrowserKey(e: KeyboardEvent): boolean {
  if (["F3", "F5", "F7", "F12"].includes(e.key)) return true;
  return (e.ctrlKey || e.metaKey) && !e.altKey && /[fghjoprsu]/.test(letterOf(e));
}

export function blockBrowserKeys(): void {
  window.addEventListener("keydown", (e) => {
    if (isBrowserKey(e)) e.preventDefault();
  });
}
