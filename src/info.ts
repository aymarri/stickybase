import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { blockBrowserKeys } from "./browser-keys";
import { SettingsPage } from "./settings";
import { UpdatePanel, type Status } from "./update";

const PAGES = ["help", "settings", "about", "licences"];

const updates = new UpdatePanel(document.getElementById("updates")!, {
  check: () => invoke("check_for_updates"),
  install: () => invoke("install_update"),
});

const settings = new SettingsPage(document.getElementById("settings")!, {
  load: () => invoke("load_settings"),
  setStartAtLogin: (on) => invoke("set_start_at_login", { on }),
  setNewNotes: (newNotes) => invoke("set_new_notes", { newNotes }),
  setFindKeys: (keys) => invoke("set_find_keys", { keys }),
  useCopy: (name) => invoke("use_copy", { name }),
  forgetDeleted: () => invoke("forget_deleted"),
  fonts: () => invoke("list_fonts"),
  setPhone: (on) => invoke("set_phone", { on }),
  setNoteOnPhone: (note, on) => invoke("set_note_on_phone", { note, on }),
  choosePhoneFolder: () => invoke("choose_phone_folder"),
  removePhoneCopy: () => invoke("remove_phone_copy"),
});

function show(page: string): void {
  // "Check for updates" in the icon's menu opens this page.
  if (page === "update") {
    history.replaceState(null, "", "#about");
    page = "about";
    void updates.check();
  }
  if (!PAGES.includes(page)) page = "help";
  for (const id of PAGES) document.getElementById(id)!.hidden = id !== page;
  document.querySelectorAll("nav a").forEach((link) => {
    if (link.getAttribute("href") === `#${page}`) link.setAttribute("aria-current", "page");
    else link.removeAttribute("aria-current");
  });
  document.querySelector("main")!.scrollTop = 0;
  if (page === "licences") void loadNotices();
  if (page === "settings") void settings.refresh();
}

// This is a long text that most people never open.
async function loadNotices(): Promise<void> {
  const { default: text } = await import("./licences.txt?raw");
  document.getElementById("notices")!.textContent = text;
}

window.addEventListener("hashchange", () => show(location.hash.slice(1)));
show(location.hash.slice(1));
// Something may have changed on a note or in the icon's menu since.
window.addEventListener("focus", () => {
  if (!document.getElementById("settings")!.hidden) void settings.lookAgain();
});
blockBrowserKeys();
document.addEventListener("contextmenu", (e) => e.preventDefault());

document.addEventListener("click", async (e) => {
  const button = (e.target as Element).closest<HTMLButtonElement>("button");
  if (!button) return;
  const { page, do: command, jump } = button.dataset;
  // Not an ordinary link, because the part of the address after the # is the page.
  if (jump) return document.getElementById(jump)!.scrollIntoView();
  const problem = document.getElementById("problem")!;
  problem.textContent = "";
  try {
    if (page) await invoke("open_page", { page });
    else if (command) await invoke(command);
  } catch (error) {
    problem.textContent = `That did not work: ${String(error)}`;
  }
});

void listen<string>("page", (e) => {
  if (e.payload === "update") show("update");
  else location.hash = e.payload;
});
void listen("phone", () => {
  if (!document.getElementById("settings")!.hidden) void settings.lookAtPhone();
});
void listen<Status>("update", (e) => updates.show(e.payload));

const info = await invoke<{ version: string; system: string }>("app_info");
document.getElementById("version")!.textContent = info.version;
const mac = info.system === "macos";
document.documentElement.classList.add(mac ? "on-mac" : "on-win");
if (mac) {
  document.querySelectorAll(".mod").forEach((key) => (key.textContent = "Cmd"));
  document.querySelectorAll(".alt").forEach((key) => (key.textContent = "Option"));
}
