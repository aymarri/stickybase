import { addDays, fullDay, nextWeek, today } from "./dates";
import { el } from "./dom";

/** The choice of a day for one item. `picked` gets the day, or nothing when the date has to go. */
export function dateChoice(due: string | undefined, picked: (day?: string) => void): HTMLElement {
  const now = today();
  const quick = ([["Today", now], ["Tomorrow", addDays(now, 1)], ["Next week", nextWeek(now)]] as const).map(
    ([name, day]) =>
      el(
        "button",
        { type: "button", title: fullDay(day), "aria-pressed": String(day === due), click: () => picked(day) },
        name,
      ),
  );
  const log = el("p", { class: "log" }, "LOG");
  const say = (what: string): void => log.append(` ${what}=${field.value}`);
  const field: HTMLInputElement = el("input", {
    type: "date", "aria-label": "Date", min: "1900-01-01", max: "9999-12-31",
    input: () => say("input"), change: () => say("change"), focus: () => say("focus"), blur: () => say("blur"),
    keydown: (e: KeyboardEvent) => { say(`key${e.key}`); if (e.key === "Enter" && field.value) picked(field.value); },
  });
  field.value = due ?? "";
  const pick = el("button", { type: "button", click: () => { try { field.showPicker(); say("shown"); } catch (e) { say(String(e)); } } }, "Pick a date");
  return el("section", { class: "dates", role: "dialog", "aria-label": "Date" },
    ...quick, pick, field, ...(due ? [el("button", { type: "button", click: () => picked() }, "Remove date")] : []), log);
}
