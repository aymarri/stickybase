import { afterEach, describe, expect, it, vi } from "vitest";
import { addDays, fullDay, labelOf, nextWeek, plainDay, today, watchDay } from "./dates";

/** The clock and the time zone of the computer. */
function at(time: string, tz = "Europe/London"): void {
  vi.stubEnv("TZ", tz);
  vi.useFakeTimers();
  vi.setSystemTime(new Date(time));
}
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllEnvs();
});

describe("days", () => {
  it("today is the day where the computer is, also west of London", () => {
    at("2026-01-09T03:00:00Z", "America/Los_Angeles");
    expect(today()).toBe("2026-01-08");
    at("2026-01-09T03:00:00Z", "Asia/Tokyo");
    expect(today()).toBe("2026-01-09");
    at("2026-01-09T12:30:00Z", "Pacific/Kiritimati");
    expect(today()).toBe("2026-01-10");
  });

  it("a saved day is the same day in every time zone", () => {
    for (const tz of ["America/Los_Angeles", "Europe/London", "Asia/Tokyo", "Pacific/Kiritimati", "America/Sao_Paulo"]) {
      at("2026-01-05T12:00:00Z", tz);
      expect(fullDay("2026-01-09")).toBe("Friday 9 January 2026");
      expect(plainDay("2026-01-09")).toBe("Fri 9 Jan 2026");
    }
  });

  it("counts over the end of a month, a year and February", () => {
    expect(addDays("2026-01-31", 1)).toBe("2026-02-01");
    expect(addDays("2026-12-31", 1)).toBe("2027-01-01");
    expect(addDays("2026-02-28", 1)).toBe("2026-03-01");
    expect(addDays("2028-02-28", 1)).toBe("2028-02-29");
    expect(addDays("2028-03-01", -1)).toBe("2028-02-29");
  });

  it("counts right on the days when the clocks change, also when that is at midnight", () => {
    for (const [tz, day, next] of [
      ["Europe/London", "2026-03-28", "2026-03-29"],
      ["Europe/London", "2026-03-29", "2026-03-30"],
      ["Europe/London", "2026-10-25", "2026-10-26"],
      ["America/New_York", "2026-11-01", "2026-11-02"],
      ["Africa/Cairo", "2026-04-23", "2026-04-24"],
      ["Africa/Cairo", "2026-04-24", "2026-04-25"],
    ] as const) {
      at("2026-01-05T12:00:00Z", tz);
      expect(addDays(day, 1)).toBe(next);
      expect(labelOf(next, false, day).text).toBe("Tomorrow");
      expect(labelOf(day, false, next).text).toBe("Yesterday");
    }
  });

  it("next week is the coming Monday, and on a Monday the one after", () => {
    expect(nextWeek("2026-01-09")).toBe("2026-01-12");
    expect(nextWeek("2026-01-11")).toBe("2026-01-12");
    expect(nextWeek("2026-01-12")).toBe("2026-01-19");
    expect(nextWeek("2026-12-29")).toBe("2027-01-04");
  });
});

describe("labels", () => {
  const label = (day: string, done = false) => labelOf(day, done, "2026-01-05");

  it("say when something is due", () => {
    expect(label("2026-01-05")).toEqual({ text: "Today", late: false, full: "Due Monday 5 January 2026" });
    expect(label("2026-01-06").text).toBe("Tomorrow");
    expect(label("2026-01-07").text).toBe("Wed 7 Jan");
    expect(label("2026-07-05").text).toBe("Sun 5 Jul");
    expect(label("2026-07-06").text).toBe("Mon 6 Jul 2026");
    expect(label("2028-02-29").text).toBe("Tue 29 Feb 2028");
  });

  it("say in words, and not only in red, that something is late", () => {
    expect(label("2026-01-04")).toEqual({
      text: "Yesterday",
      late: true,
      full: "Late. Due Sunday 4 January 2026",
    });
    expect(label("2026-01-02")).toMatchObject({ text: "3 days late", late: true });
    expect(label("2025-01-05")).toMatchObject({ text: "365 days late", late: true });
  });

  it("of something that is done are the plain date, and never late", () => {
    expect(label("2026-01-05", true)).toMatchObject({ text: "Mon 5 Jan", late: false });
    expect(label("2026-01-02", true)).toMatchObject({ text: "Fri 2 Jan", late: false, full: "Due Friday 2 January 2026" });
    expect(label("2024-01-02", true).text).toBe("Tue 2 Jan 2024");
  });
});

describe("watching the day", () => {
  it("notices midnight by itself, and only then", () => {
    at("2026-01-05T23:58:30Z");
    const changed = vi.fn();
    const stop = watchDay(changed);
    vi.advanceTimersByTime(60_000);
    expect(changed).not.toHaveBeenCalled();
    vi.advanceTimersByTime(90_000);
    expect(changed).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(23 * 60 * 60_000);
    expect(changed).toHaveBeenCalledTimes(1);
    stop();
    vi.advanceTimersByTime(48 * 60 * 60_000);
    expect(changed).toHaveBeenCalledTimes(1);
  });

  it("notices a clock that was set back, and another time zone", () => {
    at("2026-01-05T12:00:00Z");
    const changed = vi.fn();
    const stop = watchDay(changed);
    vi.setSystemTime(new Date("2026-01-03T12:00:00Z"));
    vi.advanceTimersByTime(60_000);
    expect(changed).toHaveBeenCalledTimes(1);
    vi.stubEnv("TZ", "Pacific/Kiritimati");
    vi.advanceTimersByTime(60_000);
    expect(changed).toHaveBeenCalledTimes(2);
    stop();
  });
});
