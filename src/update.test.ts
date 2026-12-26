// @vitest-environment jsdom
import { beforeEach, expect, it, vi } from "vitest";
import { UpdatePanel, type Status, type UpdateActions } from "./update";

let root: HTMLElement;
let actions: { [K in keyof UpdateActions]: ReturnType<typeof vi.fn<UpdateActions[K]>> };
let panel: UpdatePanel;
const buttons = () => [...root.querySelectorAll<HTMLButtonElement>("button:not([hidden])")];
const names = () => buttons().map((b) => b.textContent);
const click = (name: string) => buttons().find((b) => b.textContent === name)!.click();
const said = () => root.querySelector("[role=status]")!.textContent;

beforeEach(() => {
  document.body.innerHTML = "<div></div>";
  root = document.querySelector("div")!;
  actions = { check: vi.fn(), install: vi.fn<UpdateActions["install"]>().mockResolvedValue() };
  panel = new UpdatePanel(root, actions);
});

it("does nothing until the button is clicked", async () => {
  expect(names()).toEqual(["Check for updates"]);
  expect(actions.check).not.toHaveBeenCalled();
  actions.check.mockResolvedValue({ state: "newest" });
  click("Check for updates");
  expect(said()).toContain("Asking GitHub");
  expect(names()).toEqual([]);
  await vi.waitFor(() => expect(said()).toBe("You have the newest version."));
});

it("offers a new version with its notes as text, and installs only on a click", async () => {
  actions.check.mockResolvedValue({ state: "available", version: "9.9.9", notes: "- <b>Better</b>\n" });
  await panel.check();
  expect(said()).toBe("Version 9.9.9 is available.");
  expect(root.querySelector("pre")!.textContent).toBe("- <b>Better</b>");
  expect(root.querySelector("b")).toBeNull();
  expect(actions.install).not.toHaveBeenCalled();
  click("Update and restart");
  expect(actions.install).toHaveBeenCalledTimes(1);
  expect(names()).toEqual([]);
});

it("shows progress, with or without a known size", () => {
  const bar = root.querySelector("progress")!;
  expect(bar.hidden).toBe(true);
  panel.show({ state: "downloading", percent: null });
  expect([bar.hidden, bar.hasAttribute("value")]).toEqual([false, false]);
  panel.show({ state: "downloading", percent: 40 });
  expect(bar.value).toBe(40);
  panel.show({ state: "installing" });
  expect(bar.hidden).toBe(true);
});

it("a problem is explained and can be tried again", async () => {
  actions.check.mockRejectedValueOnce("broken").mockResolvedValue({ state: "newest" });
  await panel.check();
  expect(said()).toContain("broken");
  expect(names()).toEqual(["Try again", "See all versions"]);
  click("Try again");
  await vi.waitFor(() => expect(said()).toBe("You have the newest version."));
});

it("every state says something, and a Mac is sent to the versions page", () => {
  const all: Status[] = [{ state: "checking" }, { state: "byHand" }, { state: "newest" }, { state: "installing" }];
  for (const status of all) {
    panel.show(status);
    expect(said(), status.state).not.toBe("");
  }
  panel.show({ state: "byHand" });
  expect(names()).toEqual(["See all versions"]);
});
