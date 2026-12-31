import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import type { At, Change, NoteView } from "./model";
import { blockBrowserKeys } from "./browser-keys";
import { NoteEditor } from "./note";

const here = getCurrentWindow();
const root = document.getElementById("note")!;

function open(view: NoteView): NoteEditor {
  return new NoteEditor(root, view, {
    save: (content, settled) => invoke("save_note", { content, generation: view.generation, settled }),
    newNote: () => void invoke("new_note"),
    delete: () => invoke("delete_note"),
    undoDelete: () => invoke("undo_delete"),
    close: () => void invoke("close_note"),
    fonts: () => invoke("list_fonts"),
    drag: () => void here.startDragging(),
    dragLabel: (x, y) => void invoke("drag_label", { x, y }),
    nudge: (x, y, wider, taller) => void invoke("nudge", { x, y, wider, taller }),
    shrink: (shrunk) => void invoke("shrink_note", { shrunk }),
    seeThrough: (style) => void invoke("see_through", { style }),
    nextNote: () => void invoke("next_note"),
    help: () => void invoke("open_help"),
    settings: () => void invoke("open_settings"),
    copy: (text) => navigator.clipboard.writeText(text),
    find: () => void invoke("open_find"),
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
    void editor.flush();
  });
  window.addEventListener("pagehide", () => void editor.flush());
  if (!view.blocked && editor.isBlank()) editor.focusFirst();
  await here.listen<boolean>("shrunk", (e) => editor.showShrunk(e.payload));
  await here.listen<boolean>("saved", (e) => editor.showSaved(e.payload));
  // The app is about to close for an update.
  await here.listen("flush", () => void editor.flush());
  await here.listen("restored", () => editor.restored());
  // An older copy of the notes was put back.
  await here.listen("reload", async () => {
    const view = await invoke<NoteView | null>("load_note");
    if (!view) return;
    editor.close();
    editor = open(view);
  });
  await here.listen<At | null>("found", (e) => editor.point(e.payload));
  // "Find or add" leaves its changes in the app, and the note collects them.
  const takeEdits = async () => {
    for (const { id, change } of await invoke<{ id: number; change: Change }[]>("take_edits")) {
      const problem = editor.apply(change);
      if (!problem) await editor.flush();
      await invoke("edit_done", { id, problem });
    }
  };
  await here.listen("edit", takeEdits);
  await takeEdits();
}

blockBrowserKeys();

// The web view's own menu offers things like Reload, which make no sense on a note.
document.addEventListener("contextmenu", (e) => {
  if (!(e.target as Element).closest("textarea")) e.preventDefault();
});
