/**
 * Days for deadlines. A day is saved as text like "2026-01-09", without a time or a time zone,
 * so that Friday stays Friday when someone travels.
 */

export const DAYS = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
export const MONTHS = [
  "January", "February", "March", "April", "May", "June",
  "July", "August", "September", "October", "November", "December",
];

/** `new Date("2026-01-09")` would mean midnight in London, which is the day before in America. */
export function dateOf(day: string): Date {
  const [year, month, date] = day.split("-").map(Number) as [number, number, number];
  return new Date(year, month - 1, date);
}

export function dayOf(date: Date): string {
  const two = (n: number) => String(n).padStart(2, "0");
  return `${String(date.getFullYear()).padStart(4, "0")}-${two(date.getMonth() + 1)}-${two(date.getDate())}`;
}

export function today(): string {
  return dayOf(new Date());
}

/** Two days a year don't have 24 hours, so this never counts in hours. */
export function addDays(day: string, days: number): string {
  const date = dateOf(day);
  date.setDate(date.getDate() + days);
  return dayOf(date);
}

/** The same day of another month, or the last day when that month is shorter. */
export function addMonths(day: string, months: number): string {
  const date = dateOf(day);
  const target = new Date(date.getFullYear(), date.getMonth() + months + 1, 0);
  target.setDate(Math.min(date.getDate(), target.getDate()));
  return dayOf(target);
}

/** The coming Monday. On a Monday, the one after. */
export function nextWeek(day: string): string {
  return addDays(day, 7 - ((dateOf(day).getDay() + 6) % 7));
}

/** How many days `to` is after `from`. */
function daysBetween(from: string, to: string): number {
  // In UTC every day has 24 hours.
  const count = (day: string) => {
    const date = dateOf(day);
    return Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()) / 86_400_000;
  };
  return count(to) - count(from);
}

/** Like "Friday 9 January 2026". */
export function fullDay(day: string): string {
  const date = dateOf(day);
  return `${DAYS[date.getDay()]} ${date.getDate()} ${MONTHS[date.getMonth()]} ${date.getFullYear()}`;
}

/** Like "Fri 9 Jan 2026", for text that is read later. */
export function plainDay(day: string): string {
  const [name, date, month, year] = fullDay(day).split(" ") as [string, string, string, string];
  return `${name.slice(0, 3)} ${date} ${month.slice(0, 3)} ${year}`;
}

export interface Label {
  text: string;
  late: boolean;
  /** For the tooltip and for screen readers. */
  full: string;
}

/** What to show next to an item. `now` is today. */
export function labelOf(day: string, done: boolean, now: string): Label {
  const away = daysBetween(now, day);
  const late = away < 0 && !done;
  const full = `${late ? "Late. " : ""}Due ${fullDay(day)}`;
  if (late) return { text: away === -1 ? "Yesterday" : `${-away} days late`, late, full };
  if (!done && away < 2) return { text: away ? "Tomorrow" : "Today", late, full };
  // Text in this form sorts by date.
  const near = day <= addMonths(now, 6) && day >= addMonths(now, -6);
  return { text: near ? plainDay(day).slice(0, -5) : plainDay(day), late, full };
}

/**
 * Calls `changed` when it has become another day: at midnight, after sleep, or because the
 * clock or the time zone was changed. Gives a function that stops it.
 */
export function watchDay(changed: () => void): () => void {
  let known = today();
  const look = () => {
    const now = today();
    if (now === known) return;
    known = now;
    changed();
  };
  const timer = setInterval(look, 60_000);
  // Timers can be slower while a page is hidden.
  const stop = new AbortController();
  if (typeof window !== "undefined") {
    window.addEventListener("focus", look, stop);
    document.addEventListener("visibilitychange", look, stop);
  }
  return () => {
    clearInterval(timer);
    stop.abort();
  };
}
