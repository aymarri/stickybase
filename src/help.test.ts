import { expect, it } from "vitest";

const read = (files: Record<string, unknown>) => Object.values(files) as string[];
const help = read(import.meta.glob("../info.html", { query: "?raw", import: "default", eager: true }))[0]!;
const app = [
  ...read(import.meta.glob(["./*.ts", "!./*.test.ts"], { query: "?raw", import: "default", eager: true })),
  ...read(import.meta.glob("../src-tauri/src/tray.rs", { query: "?raw", import: "default", eager: true })),
].join("\n");

// Names of buttons and choices are bold in Help. When one changes in the app, Help has to follow.
it("Help uses the names that are in the app", () => {
  const names = [...help.matchAll(/<b>(.*?)<\/b>/g)].map((m) => m[1]!.replace(/^\+ /, ""));
  expect(names.length).toBeGreaterThan(20);
  expect([...new Set(names)].filter((name) => !app.includes(`"${name}"`))).toEqual([]);
});

it("each link to another part of Help leads somewhere", () => {
  const parts = [...help.matchAll(/data-jump="(.*?)"/g)].map((m) => m[1]);
  expect(parts.length).toBeGreaterThan(0);
  for (const part of parts) expect(help).toContain(`id="${part}"`);
});
