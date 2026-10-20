async function sendReminder(user, send, record, attempts = 3) {
  let lastError;
  for (let attempt = 0; attempt < attempts; attempt++) {
    try {
      await send(user, "Your appointment is tomorrow.");
      await record(user);
      return;
    } catch (error) {
      lastError = error;
    }
  }
  throw lastError;
}

module.exports = { sendReminder };
