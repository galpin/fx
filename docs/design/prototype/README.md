# Reading the prototype

`floor.prototype.html` is the full prototype: markup at the top, then one script containing data, helpers and a `Component` class. It was built in a design tool's runtime (`support.js`, `{{…}}` bindings, `sc-if`/`sc-for`), so it won't run on its own; read it as reference code. `handoff.board.html` is the design-language board from the same canvas; `../handoff.md` is its Markdown version and the one to follow (installed as `docs/design/`).

Treat all data in it as simulated (see `../feature-inventory.md`).

## Where to look

| Topic | Where |
|---|---|
| Theme tokens (Latte, Mocha) | `F_THEMES`, `F_THEME_KEYS` |
| Labels | `fLabel`, `F_LABEL_TONE` |
| Floor projection and camera | `geo()`, `proj()`, the camera block in `frame()` |
| Floor drawing: lanes, needs-you band, labels | `drawFloor()` |
| Agent swarms, pulse, labels | `drawAgent()` |
| Progress trails | `drawTrails()` |
| Rows and depth layout of agents | `stepSim()` (the target x/z part) |
| Issues ⇄ Agents scene transition | `stepView()` |
| Queue card fly-in | `drawCard()`, `drawDeck()`, `feed()`, `startIssue()` |
| Panel ⇄ workspace morph and dismiss | `panelClip()`, `toggleExpand()`, `closeFocus()`, and the `m*`, `p*`, `w*` values in `renderVals()` |
| OpenSpec viewer content model | `fOpenSpec()` |
| Diff model | `fBuildWs()` |
| Terminal transcript model | `fTerm()`, `fShell()` (fake shell — replace) |
| Event log entries | `logEvt()`, `onTransition()` |
| Inline editing and Markdown round-trip | `fBodyToMd()`, `fMdToBody()`, the `editing` handlers in `renderVals()` |
| The cat | `catShape()`, `drawCat()`, `petCat()` |
| Motion tokens and keyframes | the `<style>` block at the top |
