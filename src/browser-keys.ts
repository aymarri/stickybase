/** Keys that would make the web view act like a browser: reload, print, find, save and so on. */
export function isBrowserKey(e: KeyboardEvent): boolean {
  if (["F3", "F5", "F7", "F12"].includes(e.key)) return true;
  return (e.ctrlKey || e.metaKey) && !e.altKey && "fghjoprsu".includes(e.key.toLowerCase());
}

export function blockBrowserKeys(): void {
  window.addEventListener("keydown", (e) => {
    if (isBrowserKey(e)) e.preventDefault();
  });
}
