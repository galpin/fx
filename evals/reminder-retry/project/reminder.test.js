const test = require("node:test");
const assert = require("node:assert");
const { sendReminder } = require("./reminder");

test("sends once when everything works", async () => {
  const sent = [];
  await sendReminder({ name: "ann" }, async (user) => sent.push(user.name), async () => {});
  assert.deepStrictEqual(sent, ["ann"]);
});

test("retries a send that fails", async () => {
  let calls = 0;
  const send = async () => {
    if (++calls === 1) throw new Error("network");
  };
  await sendReminder({ name: "ann" }, send, async () => {});
  assert.strictEqual(calls, 2);
});
