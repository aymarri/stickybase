import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { NoteView } from "./model";
import { blockBrowserKeys } from "./browser-keys";
import { NoteEditor } from "./note";

const here = getCurrentWindow();
const root = document.getElementById("note")!;

function open(view: NoteView): NoteEditor {
  return new NoteEditor(root, view, {
    save: (content) => invoke("save_note", { content, generation: view.generation }),
    newNote: () => void invoke("new_note"),
    delete: () => invoke("delete_note"),
    undoDelete: () => invoke("undo_delete"),
    close: () => void invoke("close_note"),
    fonts: () => invoke("list_fonts"),
    drag: () => void here.startDragging(),
    nudge: (x, y, wider, taller) => void invoke("nudge", { x, y, wider, taller }),
    nextNote: () => void invoke("next_note"),
    help: () => void invoke("open_help"),
    resize: (corner) => void here.startResizeDragging(corner as "SouthEast"),
    openLink: (address) => invoke("open_link", { address }),
  });
}

const view = await invoke<NoteView | null>("load_note");
if (view) {
  let editor = open(view);
  window.addEventListener("keydown", (e) => {
    if (editor.onKey(e)) e.preventDefault();
  });
  let width = 0;
  new ResizeObserver(() => {
    // Only the width changes how text wraps.
    if (root.clientWidth === width) return;
    width = root.clientWidth;
    editor.fitAll();
  }).observe(root);
  // A note that is not in use hides its buttons, even if the cursor is still in it.
  const away = (is: boolean) => root.classList.toggle("away", is);
  away(!document.hasFocus());
  window.addEventListener("focus", () => away(false));
  window.addEventListener("blur", () => {
    away(true);
    editor.flush();
  });
  window.addEventListener("pagehide", () => editor.flush());
  if (!view.blocked && editor.isBlank()) editor.focusFirst();
  await here.listen<boolean>("saved", (e) => editor.showSaved(e.payload));
  // The app is about to close for an update.
  await here.listen("flush", () => editor.flush());
  await here.listen("restored", () => editor.restored());
  // An older copy of the notes was put back.
  await here.listen("reload", async () => {
    const view = await invoke<NoteView | null>("load_note");
    if (!view) return;
    editor.close();
    editor = open(view);
  });
}

blockBrowserKeys();

// The web view's own menu offers things like Reload, which make no sense on a note.
document.addEventListener("contextmenu", (e) => {
  if (!(e.target as Element).closest("textarea")) e.preventDefault();
});
