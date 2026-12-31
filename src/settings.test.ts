// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from "vitest";
import { keysOf, shown } from "./find-keys";
import type { Phone } from "./phone";
import { dayName, SettingsPage, type Settings, type SettingsActions } from "./settings";

let root: HTMLElement;
let actions: { [K in keyof SettingsActions]: ReturnType<typeof vi.fn<SettingsActions[K]>> };
let page: SettingsPage;
const phone = (part: Partial<Phone> = {}): Phone => ({
  on: false, folder: null, copied: false, health: "waiting", copiedAt: null, leftOut: 0,
  notes: [{ id: 3, name: "Shop", picked: false }, { id: 5, name: "", picked: false }],
  ...part,
});
const settings = (part: Partial<Settings> = {}): Settings => ({
  startAtLogin: true,
  newNotes: { background: "#ffe27a", font: "Nunito", fontSize: 15, solid: 100, finishedLast: false },
  findKeys: { keys: "CommandOrControl+Alt+KeyN", problem: null },
  copies: [
    { name: "before-2026-12-27-140509.json", day: "2026-12-27", time: "140509", notes: ["Now"] },
    { name: "notes-2026-12-21.json", day: "2026-12-21", time: null, notes: ["Today", "", "Lisbon"] },
  ],
  deleted: 2,
  phone: phone(),
  ...part,
});
const click = (name: string) =>
  [...root.querySelectorAll("button")].find((b) => b.textContent === name || b.getAttribute("aria-label") === name)!.click();
const text = () => root.textContent!;

beforeEach(() => {
  vi.useFakeTimers({ now: new Date(2026, 11, 27), toFake: ["Date"] });
  document.body.innerHTML = "<div></div>";
  root = document.querySelector("div")!;
  actions = {
    load: vi.fn<SettingsActions["load"]>().mockResolvedValue(settings()),
    setStartAtLogin: vi.fn<SettingsActions["setStartAtLogin"]>().mockResolvedValue(false),
    setNewNotes: vi.fn<SettingsActions["setNewNotes"]>().mockResolvedValue(),
    setFindKeys: vi.fn<SettingsActions["setFindKeys"]>().mockResolvedValue(),
    useCopy: vi.fn<SettingsActions["useCopy"]>().mockResolvedValue(),
    forgetDeleted: vi.fn<SettingsActions["forgetDeleted"]>().mockResolvedValue(),
    fonts: vi.fn<SettingsActions["fonts"]>().mockResolvedValue(["Arial"]),
    setPhone: vi.fn<SettingsActions["setPhone"]>().mockResolvedValue(),
    setNoteOnPhone: vi.fn<SettingsActions["setNoteOnPhone"]>().mockResolvedValue(),
    choosePhoneFolder: vi.fn<SettingsActions["choosePhoneFolder"]>().mockResolvedValue(),
    removePhoneCopy: vi.fn<SettingsActions["removePhoneCopy"]>().mockResolvedValue(),
  };
  page = new SettingsPage(root, actions);
});

it("has a button for the folder with the notes file", () => {
  const button = [...root.querySelectorAll("button")].find((b) => b.textContent === "Open the notes folder");
  expect(button?.dataset.do).toBe("open_notes_folder");
});

it("lists the copies by day, with what is in them", async () => {
  await page.refresh();
  expect(text()).toContain("Before you went back, on Sunday 27 December at 14:05");
  expect(text()).toContain("Monday 21 December");
  expect(text()).toContain("3 notes: Today, Blank note, Lisbon");
  expect(dayName("2025-01-02")).toBe("Thursday 2 January 2025");
});

it("asks before it replaces the notes", async () => {
  await page.refresh();
  click("Use these notes: Monday 21 December");
  expect(actions.useCopy).not.toHaveBeenCalled();
  click("Cancel");
  expect(text()).not.toContain("Replace my notes");
  click("Use these notes: Monday 21 December");
  click("Replace my notes");
  expect(actions.useCopy).toHaveBeenCalledWith("notes-2026-12-21.json");
  await vi.waitFor(() => expect(text()).toContain("Your notes are now the ones from Monday 21 December."));
});

it("keeps a question that is opened while it loads again", async () => {
  await page.refresh();
  let answer!: (now: Settings) => void;
  actions.load.mockReturnValueOnce(new Promise((resolve) => (answer = resolve)));
  // What happens when someone switches to the window and clicks straight away.
  const looking = page.lookAgain();
  click("Use these notes: Monday 21 December");
  answer(settings({ deleted: 3 }));
  await looking;
  click("Replace my notes");
  expect(actions.useCopy).toHaveBeenCalledWith("notes-2026-12-21.json");
  // Its own answer still closes it.
  await vi.waitFor(() => expect(text()).toContain("Your notes are now the ones from Monday 21 December."));
  await vi.waitFor(() => expect(text()).not.toContain("Replace my notes"));
});

it("does not look again while a question is open", async () => {
  await page.refresh();
  click("Remove deleted notes and old copies");
  await page.lookAgain();
  expect(actions.load).toHaveBeenCalledTimes(1);
  expect(text()).toContain("Remove for good");
});

it("says so when it fails", async () => {
  actions.useCopy.mockRejectedValue("full");
  await page.refresh();
  click("Use these notes: Monday 21 December");
  click("Replace my notes");
  await vi.waitFor(() => expect(text()).toContain("your notes have not been changed"));
});

it("asks before it removes deleted notes, and offers it only when there is something", async () => {
  await page.refresh();
  expect(text()).toContain("There are 2 now.");
  click("Remove deleted notes and old copies");
  expect(actions.forgetDeleted).not.toHaveBeenCalled();
  actions.load.mockResolvedValue(settings({ copies: [], deleted: 0 }));
  click("Remove for good");
  await vi.waitFor(() => expect(text()).toContain("Deleted notes and old copies are gone."));
  await vi.waitFor(() => expect(text()).toContain("There are none now."));
  expect(text()).not.toContain("Remove deleted notes and old copies");
});

it("shows what is really set for starting at login", async () => {
  await page.refresh();
  const box = root.querySelector<HTMLInputElement>(".switch input")!;
  expect(box.checked).toBe(true);
  actions.setStartAtLogin.mockResolvedValue(true);
  box.click();
  expect(actions.setStartAtLogin).toHaveBeenCalledWith(false);
  await vi.waitFor(() => expect(box.checked).toBe(true));
});

it("saves how new notes look", async () => {
  await page.refresh();
  click("Slate");
  root.querySelector<HTMLInputElement>(".look .switch input")!.click();
  expect(actions.setNewNotes).toHaveBeenLastCalledWith({
    background: "#2e3440", font: "Nunito", fontSize: 15, solid: 100, finishedLast: true,
  });
});

const press = (key: string, code: string, more: KeyboardEventInit = {}) =>
  document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key, code, bubbles: true, cancelable: true, ...more }));

it("changes the keys for Find or add, and only to keys that can be used", async () => {
  await page.refresh();
  expect(text()).toContain("Press Ctrl + Alt + N in any app");
  click("Change the keys");
  press("Control", "ControlLeft", { ctrlKey: true });
  press("c", "KeyC", { ctrlKey: true });
  expect(actions.setFindKeys).not.toHaveBeenCalled();
  expect(text()).toContain("Hold two of Ctrl, Alt and Shift");
  actions.setFindKeys.mockRejectedValueOnce("Another app already uses these keys.");
  press("J", "KeyJ", { ctrlKey: true, shiftKey: true });
  await vi.waitFor(() => expect(text()).toContain("Ctrl + Shift + J: Another app already uses these keys."));
  press("K", "KeyK", { ctrlKey: true, shiftKey: true });
  await vi.waitFor(() => expect(text()).toContain("Press Ctrl + Shift + K in any app"));
  expect(actions.setFindKeys).toHaveBeenLastCalledWith("Control+Shift+KeyK");
});

it("turns the keys off, and Escape leaves them as they were", async () => {
  await page.refresh();
  click("Change the keys");
  press("Escape", "Escape");
  expect(text()).toContain("Press Ctrl + Alt + N in any app");
  click("Turn off");
  await vi.waitFor(() => expect(text()).toContain("No keys are set."));
  expect(actions.setFindKeys).toHaveBeenCalledWith(null);
});

it("says when the saved keys do not work", async () => {
  actions.load.mockResolvedValue(settings({ findKeys: { keys: "Control+Alt+KeyN", problem: "Another app uses them." } }));
  await page.refresh();
  expect(text()).toContain("These keys don't work now. Another app uses them.");
});

it("reads keys by the letter that is on them", () => {
  const key = (key: string, code: string, more: KeyboardEventInit) => keysOf(new KeyboardEvent("keydown", { key, code, ...more }));
  // On a French keyboard, the A is where others have the Q.
  expect(key("a", "KeyQ", { ctrlKey: true, altKey: true })).toBe("Control+Alt+KeyA");
  expect(key("ń", "KeyN", { modifierAltGraph: true })).toBe("Control+Alt+KeyN");
  expect(key("N", "KeyN", { shiftKey: true })).toBeUndefined();
  expect(key("F9", "F9", { ctrlKey: true })).toBe("Control+F9");
  expect(shown("Control+Shift+Digit1")).toBe("Ctrl + Shift + 1");
});

const box = (name: string) =>
  [...root.querySelectorAll("label")].find((label) => label.textContent === name)!.querySelector("input")!;
const isShown = (name: string) => {
  const found = [...root.querySelectorAll("button, h3")].find((e) => e.textContent === name);
  return !!found && !found.closest("[hidden]");
};
const showPhone = async (part: Partial<Phone>) => {
  actions.load.mockResolvedValue(settings({ phone: phone(part) }));
  await page.refresh();
};

it("shows nothing about the phone until it is turned on, and then asks for a folder", async () => {
  await page.refresh();
  expect(box("Show notes on my phone").checked).toBe(false);
  expect(isShown("Choose a folder") || isShown("Notes on your phone") || isShown("Remove the copy")).toBe(false);
  actions.load.mockResolvedValue(settings({ phone: phone({ on: true, health: "nofolder" }) }));
  box("Show notes on my phone").click();
  expect(actions.setPhone).toHaveBeenCalledWith(true);
  await vi.waitFor(() => expect(isShown("Choose a folder")).toBe(true));
  expect(text()).toContain("Nothing is copied until then.");
  click("Choose a folder");
  expect(actions.choosePhoneFolder).toHaveBeenCalled();
});

it("lets someone pick notes for the phone, and keeps the keyboard there", async () => {
  await showPhone({ on: true, folder: "G:\\My Drive", health: "fine", copiedAt: 1 });
  expect(text()).toContain("Pick the notes that you want on your phone.");
  const picked = phone().notes.map((note) => ({ ...note, picked: note.id === 5 }));
  actions.load.mockResolvedValue(settings({ phone: phone({ on: true, folder: "G:\\My Drive", notes: picked }) }));
  box("Blank note").focus();
  box("Blank note").click();
  expect(actions.setNoteOnPhone).toHaveBeenCalledWith(5, true);
  await vi.waitFor(() => expect(text()).toContain("One moment…"));
  expect(box("Blank note").checked && !box("Shop").checked).toBe(true);
  expect(document.activeElement).toBe(box("Blank note"));
});

it("says how the copy for the phone is going", async () => {
  const on = { on: true, folder: "G:\\My Drive", notes: [{ id: 3, name: "Shop", picked: true }] };
  const at = (...time: [number, number, number, number, number]) => new Date(...time).getTime() / 1000;
  await showPhone({ ...on, health: "fine", copiedAt: at(2026, 11, 27, 9, 5) });
  expect(text()).toContain("Last copied today at 09:05.");
  await showPhone({ ...on, health: "fine", copiedAt: at(2026, 11, 26, 9, 5), leftOut: 3 });
  expect(text()).toContain("Last copied on 26 December at 09:05. 3 items did not fit.");
  await showPhone({ ...on, health: "missing" });
  expect(text()).toContain("This folder is not there now.");
  await showPhone({ ...on, health: "refused" });
  expect(text()).toContain("can't write in this folder");
});

it("offers to remove the copy for the phone after it is turned off", async () => {
  await showPhone({ folder: "G:\\My Drive", copied: true });
  actions.removePhoneCopy.mockRejectedValueOnce("Its folder may not be there now.");
  click("Remove the copy");
  await vi.waitFor(() => expect(text()).toContain("Its folder may not be there now."));
  actions.load.mockResolvedValue(settings({ phone: phone({ folder: "G:\\My Drive" }) }));
  click("Remove the copy");
  await vi.waitFor(() => expect(isShown("Remove the copy")).toBe(false));
  expect(text()).not.toContain("Its folder may not be there now.");
});
