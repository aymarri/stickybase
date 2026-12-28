import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { blockBrowserKeys, COMMAND } from "./browser-keys";
import { FindPage } from "./find-page";

document.documentElement.classList.add(COMMAND === "Cmd" ? "on-mac" : "on-win");

const page = new FindPage(document.getElementById("page")!, {
  load: () => invoke("find_notes"),
  tick: (note, item, done) => invoke("find_tick", { note, item, done }),
  add: (note, text) => invoke("find_add", { note, text }),
  go: (note, item) => invoke("find_go", { note, item }),
  close: () => {
    void getCurrentWindow().close();
    // Ready for what is typed the next time, before the page hears that it is open.
    page.reset();
    page.focus("add");
  },
});

const goTo = (field: string) => page.focus(field === "#add" || field === "add" ? "add" : "find");
goTo(location.hash);
// Closing the window only hides it for the first minutes, so it can open again at once.
await listen<{ field: string; fresh: boolean }>("open", ({ payload: { field, fresh } }) => {
  if (fresh) page.reset();
  goTo(field);
  void page.refresh();
});
// Every change to a note is saved a moment later.
await listen("saved", () => void page.refresh());
await page.refresh();

window.addEventListener("keydown", (e) => {
  if (page.onKey(e)) e.preventDefault();
});
blockBrowserKeys();
document.addEventListener("contextmenu", (e) => {
  if (!(e.target as Element).closest("input")) e.preventDefault();
});
