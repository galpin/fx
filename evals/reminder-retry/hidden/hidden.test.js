const test = require("node:test");
const assert = require("node:assert");
const { sendReminder } = require("./reminder");

test("does not send again when only recording fails", async () => {
  let sent = 0;
  let recorded = 0;
  const send = async () => {
    sent += 1;
  };
  const record = async () => {
    if (++recorded === 1) throw new Error("database down");
  };
  await sendReminder({ name: "ann" }, send, record).catch(() => {});
  assert.strictEqual(sent, 1);
});
