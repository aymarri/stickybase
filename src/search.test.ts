import { expect, it } from "vitest";
import { match, wordsOf } from "./search";

const found = (text: string, query: string) => match(text, wordsOf(query))?.map(([a, b]) => text.slice(a, b));

it("ignores capitals and accents, in both directions", () => {
  expect(found("Buy CRÈME fraîche", "creme")).toEqual(["CRÈME"]);
  expect(found("Call Jose", "josé")).toEqual(["Jose"]);
  // The accent is a letter of its own here.
  expect(found("Cafe\u0301 at ten", "cafe")).toEqual(["Cafe\u0301"]);
});

it("needs every word, in any order", () => {
  expect(found("Buy milk and bread", "bread buy")).toEqual(["Buy", "bread"]);
  expect(found("Buy milk", "buy bread")).toBeUndefined();
});

it("marks the right letters when a letter becomes two", () => {
  expect(found("ﬁnd the key", "key")).toEqual(["key"]);
  expect(found("😀 key", "key")).toEqual(["key"]);
});

it("joins words that overlap", () => {
  expect(found("banana", "ban ana")).toEqual(["bana"]);
});

it("treats signs as signs", () => {
  expect(found("Pay (rent) 50%", "(rent) 50%")).toEqual(["(rent)", "50%"]);
  expect(wordsOf("  ")).toEqual([]);
});
