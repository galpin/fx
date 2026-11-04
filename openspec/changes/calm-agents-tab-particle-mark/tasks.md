## 1. Mark

- [ ] 1.1 In `Comet.tsx`, make `beat()` return 4800 with no argument, remove `TURN`, and use the gentler `RING`, swirl and `TAIL` values; update `Comet.test.ts` for the new beat and radius
- [ ] 1.2 Add the calm state (`working === 0 && needs > 0`): particles rest gathered, one dot each, and the needs-you alpha pulses on a 2.2s period of `time`; reduced motion rests at full alpha. Test the pulse period is 2.2s and independent of the beat

## 2. Docs and stories

- [ ] 2.1 Update `docs/design/README.md` (the rest-motion line and the floating groups line) and add a calm-state note to the `CometNeedsYou` story; check `CometWorking`, `CometMixed` still read right
