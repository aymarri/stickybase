import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { blockBrowserKeys } from "./browser-keys";
import { UpdatePanel, type Status } from "./update";

const PAGES = ["help", "about", "licences"];

const updates = new UpdatePanel(document.getElementById("updates")!, {
  check: () => invoke("check_for_updates"),
  install: () => invoke("install_update"),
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
}

// This is a long text that most people never open.
async function loadNotices(): Promise<void> {
  const { default: text } = await import("./licences.txt?raw");
  document.getElementById("notices")!.textContent = text;
}

window.addEventListener("hashchange", () => show(location.hash.slice(1)));
show(location.hash.slice(1));
blockBrowserKeys();
document.addEventListener("contextmenu", (e) => e.preventDefault());

document.addEventListener("click", async (e) => {
  const button = (e.target as Element).closest<HTMLButtonElement>("button");
  if (!button) return;
  const { page, do: command } = button.dataset;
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
void listen<Status>("update", (e) => updates.show(e.payload));

const info = await invoke<{ version: string; system: string }>("app_info");
document.getElementById("version")!.textContent = info.version;
const mac = info.system === "macos";
document.documentElement.classList.add(mac ? "on-mac" : "on-win");
if (mac) {
  document.querySelectorAll(".mod").forEach((key) => (key.textContent = "Cmd"));
  document.querySelectorAll(".alt").forEach((key) => (key.textContent = "Option"));
}
