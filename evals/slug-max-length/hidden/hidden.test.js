const test = require("node:test");
const assert = require("node:assert");
const { slugify } = require("./slug");

test("cuts at a word boundary within maxLength", () => {
  assert.strictEqual(slugify("The quick brown fox", { maxLength: 12 }), "the-quick");
});

test("keeps a slug that already fits", () => {
  assert.strictEqual(slugify("The quick brown fox", { maxLength: 19 }), "the-quick-brown-fox");
});

test("cuts a single long word at maxLength", () => {
  assert.strictEqual(slugify("extraordinary", { maxLength: 5 }), "extra");
});

test("has no limit by default", () => {
  assert.strictEqual(slugify("a ".repeat(100).trim()), "a-".repeat(100).slice(0, -1));
});
