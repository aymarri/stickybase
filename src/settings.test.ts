// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from "vitest";
import { dayName, SettingsPage, type Settings, type SettingsActions } from "./settings";

let root: HTMLElement;
let actions: { [K in keyof SettingsActions]: ReturnType<typeof vi.fn<SettingsActions[K]>> };
let page: SettingsPage;
const settings = (part: Partial<Settings> = {}): Settings => ({
  startAtLogin: true,
  newNotes: { background: "#ffe27a", font: "Nunito", fontSize: 15, finishedLast: false },
  copies: [
    { name: "before-2026-12-27-140509.json", day: "2026-12-27", time: "140509", notes: ["Now"] },
    { name: "notes-2026-12-21.json", day: "2026-12-21", time: null, notes: ["Today", "", "Lisbon"] },
  ],
  deleted: 2,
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
    useCopy: vi.fn<SettingsActions["useCopy"]>().mockResolvedValue(),
    forgetDeleted: vi.fn<SettingsActions["forgetDeleted"]>().mockResolvedValue(),
    fonts: vi.fn<SettingsActions["fonts"]>().mockResolvedValue(["Arial"]),
  };
  page = new SettingsPage(root, actions);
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
    background: "#2e3440", font: "Nunito", fontSize: 15, finishedLast: true,
  });
});
