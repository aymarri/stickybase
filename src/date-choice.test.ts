// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { dateChoice } from "./date-choice";

const picked = vi.fn();
const resized = vi.fn();
let choice: HTMLElement;
const named = (name: string) =>
  [...choice.querySelectorAll("button")].find((b) => [b.textContent, b.getAttribute("aria-label")].includes(name))!;
const press = (key: string) =>
  document.activeElement!.dispatchEvent(new KeyboardEvent("keydown", { key, bubbles: true, cancelable: true }));
const month = () => choice.querySelector(".month")!.textContent;
const focused = () => document.activeElement!.getAttribute("aria-label");
const heads = () => [...choice.querySelectorAll(".weekday")].map((d) => d.textContent).join(" ");

function open(due?: string, language = "en-GB"): void {
  vi.spyOn(navigator, "language", "get").mockReturnValue(language);
  choice = dateChoice(due, picked, resized);
  document.body.replaceChildren(choice);
}
beforeEach(() => {
  vi.useFakeTimers({ toFake: ["Date"], now: new Date(2026, 0, 5, 10) });
  picked.mockClear();
  resized.mockClear();
});
afterEach(() => vi.useRealTimers());

it("has buttons for the usual days, and marks the one that is chosen", () => {
  open("2026-01-06");
  expect(named("Tomorrow").getAttribute("aria-pressed")).toBe("true");
  expect(named("Today").getAttribute("aria-pressed")).toBe("false");
  named("Next week").click();
  expect(picked).toHaveBeenCalledWith("2026-01-12");
  named("Remove date").click();
  expect(picked).toHaveBeenLastCalledWith();
  open();
  expect(named("Remove date")).toBeUndefined();
});

it("shows six whole weeks of the month, on the date there is or on today", () => {
  open("2026-02-20");
  named("Pick a date").click();
  expect(resized).toHaveBeenCalled();
  expect(month()).toBe("February 2026");
  expect(focused()).toBe("Friday 20 February 2026");
  expect(document.activeElement!.getAttribute("aria-pressed")).toBe("true");
  const days = [...choice.querySelectorAll(".day")];
  expect(days).toHaveLength(42);
  expect(days[0]!.getAttribute("aria-label")).toBe("Monday 26 January 2026");
  open();
  named("Pick a date").click();
  expect(focused()).toBe("Monday 5 January 2026");
  expect(document.activeElement!.getAttribute("aria-current")).toBe("date");
});

it("starts the week where people are used to it", () => {
  open("2026-02-20");
  named("Pick a date").click();
  expect(heads()).toBe("Mo Tu We Th Fr Sa Su");
  open("2026-02-20", "en-US");
  named("Pick a date").click();
  expect(heads()).toBe("Su Mo Tu We Th Fr Sa");
  expect(choice.querySelector(".day")!.getAttribute("aria-label")).toBe("Sunday 1 February 2026");
});

it("goes to other months with the arrows and picks a day with a click", () => {
  open("2026-12-31");
  named("Pick a date").click();
  named("Next month").focus();
  named("Next month").click();
  expect(month()).toBe("January 2027");
  // Not on a day, so that the next click is on the same arrow.
  expect(document.activeElement).toBe(named("Next month"));
  named("Next month").click();
  expect(month()).toBe("February 2027");
  named("Previous month").click();
  named("Saturday 9 January 2027").click();
  expect(picked).toHaveBeenCalledWith("2027-01-09");
});

it("can be used with only the keyboard, over the end of a month", () => {
  open("2026-01-31");
  named("Pick a date").click();
  press("ArrowRight");
  expect([focused(), month()]).toEqual(["Sunday 1 February 2026", "February 2026"]);
  press("ArrowUp");
  expect(focused()).toBe("Sunday 25 January 2026");
  press("ArrowDown");
  press("ArrowLeft");
  expect(focused()).toBe("Saturday 31 January 2026");
  // February has no 31st.
  press("PageDown");
  expect(focused()).toBe("Saturday 28 February 2026");
  press("PageUp");
  expect(focused()).toBe("Wednesday 28 January 2026");
  expect(choice.querySelectorAll('.day[tabindex="0"]')).toHaveLength(1);
  (document.activeElement as HTMLElement).click();
  expect(picked).toHaveBeenCalledWith("2026-01-28");
});
