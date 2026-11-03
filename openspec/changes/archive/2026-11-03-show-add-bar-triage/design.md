## Decision

`App` keeps the `triaging` list and gains `track(n, run)`: it adds `n`, awaits `run()`, and removes `n` in a `finally`. `triage(n)` uses it, and `CommandBar` gets it as a prop and wraps its triage call: `await track(number, () => api(...))`. The bar keeps calling `api` itself so a failure still throws into its row's `failed` state, which `act` would swallow.
