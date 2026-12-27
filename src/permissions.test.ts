import { expect, it } from "vitest";

const read = (files: Record<string, unknown>) => Object.entries(files) as [string, string][];
const sources = read(import.meta.glob("./*.ts", { query: "?raw", import: "default", eager: true }));
const pages = read(import.meta.glob("../*.html", { query: "?raw", import: "default", eager: true }));
const capabilities = import.meta.glob<{ permissions: string[] }>("../src-tauri/capabilities/*.json", {
  import: "default",
  eager: true,
});
const file = (name: string, from = sources) => from.find(([path]) => path.endsWith(`/${name}`))![1];
const allowed = (name: string) =>
  capabilities[`../src-tauri/capabilities/${name}.json`]!.permissions
    .filter((p) => p.startsWith("allow-"))
    .map((p) => p.slice(6).replaceAll("-", "_"))
    .sort();
const asked = (text: string) =>
  [...text.matchAll(/invoke(?:<[^(]*>)?\("(\w+)"/g), ...text.matchAll(/data-do="(\w+)"/g)].map((m) => m[1]!);
const unique = (names: string[]) => [...new Set(names)].sort();

// A command that is missing in a capability file fails only when someone uses it.
it("each window may ask for exactly what it needs", () => {
  expect(allowed("default")).toEqual(unique(asked(file("main.ts"))));
  expect(allowed("info")).toEqual(unique([...asked(file("info.ts")), ...asked(file("info.html", pages))]));
  expect(allowed("find")).toEqual(unique(asked(file("find.ts"))));
});
