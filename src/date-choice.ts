import { addDays, addMonths, DAYS, dateOf, dayOf, fullDay, MONTHS, nextWeek, today } from "./dates";
import { el } from "./dom";

const WEEKS = 6;

/**
 * The choice of a day for one item. `picked` gets the day, or nothing when the date has to go.
 * `resized` is called when it becomes taller.
 *
 * The browser has a calendar of its own, but that is a separate window. It would cover the apps
 * in front of a note, and near the edge of the screen a part of it can't be seen.
 */
export function dateChoice(due: string | undefined, picked: (day?: string) => void, resized: () => void): HTMLElement {
  const now = today();
  const button = (name: string, click: () => void, day?: string) =>
    el("button", { type: "button", "aria-pressed": day && String(day === due), click }, name);
  const root = el(
    "section",
    { class: "dates", role: "group", "aria-label": "Date" },
    // No tooltips here. They would cover the buttons below.
    ...([["Today", now], ["Tomorrow", addDays(now, 1)], ["Next week", nextWeek(now)]] as const).map(([name, day]) =>
      button(name, () => picked(day), day),
    ),
    button("Pick a date", () => {
      const { calendar, focus } = monthCalendar(due, now, picked);
      root.replaceChildren(calendar);
      resized();
      focus();
    }),
    ...(due ? [button("Remove date", () => picked())] : []),
  );
  return root;
}

function monthCalendar(due: string | undefined, now: string, picked: (day: string) => void) {
  /** The day that the arrow keys go from. It also says which month to show. */
  let at = due ?? now;
  const month = el("span", { class: "month", role: "status" });
  const days = el("div", {
    class: "days",
    keydown: (e: KeyboardEvent) => {
      const step = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -7, ArrowDown: 7 }[e.key];
      if (step) at = addDays(at, step);
      else if (e.key === "PageUp" || e.key === "PageDown") at = addMonths(at, e.key === "PageUp" ? -1 : 1);
      else return;
      e.preventDefault();
      show();
      focus();
    },
  });
  const turn = (name: string, sign: string, months: number) =>
    el("button", { type: "button", "aria-label": name, click: () => ((at = addMonths(at, months)), show()) }, sign);
  const first = firstWeekday();

  const show = () => {
    const date = dateOf(at);
    month.textContent = `${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
    const start = dayOf(new Date(date.getFullYear(), date.getMonth(), 1));
    const from = addDays(start, -((dateOf(start).getDay() - first + 7) % 7));
    days.replaceChildren(
      ...DAYS.map((_, i) => el("span", { class: "weekday", "aria-hidden": "true" }, DAYS[(first + i) % 7]!.slice(0, 2))),
      ...Array.from({ length: 7 * WEEKS }, (_, i) => {
        const day = addDays(from, i);
        return el(
          "button",
          {
            type: "button",
            class: day.slice(0, 7) === at.slice(0, 7) ? "day" : "day other",
            tabindex: day === at ? "0" : "-1",
            "aria-label": fullDay(day),
            "aria-pressed": String(day === due),
            "aria-current": day === now ? "date" : undefined,
            click: () => picked(day),
          },
          String(dateOf(day).getDate()),
        );
      }),
    );
  };
  const focus = () => days.querySelector<HTMLElement>('[tabindex="0"]')!.focus();
  show();
  const calendar = el(
    "div",
    { class: "calendar" },
    el("div", { class: "turn" }, turn("Previous month", "‹", -1), month, turn("Next month", "›", 1)),
    days,
  );
  return { calendar, focus };
}

/** The day that a week starts with where this person is. 0 is Sunday. */
function firstWeekday(): number {
  type WithWeek = Intl.Locale & { getWeekInfo?(): { firstDay: number }; weekInfo?: { firstDay: number } };
  try {
    const here: WithWeek = new Intl.Locale(navigator.language);
    return ((here.getWeekInfo?.() ?? here.weekInfo)?.firstDay ?? 1) % 7;
  } catch {
    return 1;
  }
}
