# Reading the prototype

`floor.prototype.html` is the full prototype: markup at the top, then one script containing data, helpers and a `Component` class. It was built in a design tool's runtime (`support.js`, `{{…}}` bindings, `sc-if`/`sc-for`), so it won't run on its own; read it as reference code. `handoff.board.html` is the design-language board from the same canvas; its Markdown version is `docs/design/README.md`, and that is the one to follow.

Treat all data in it as simulated.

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

## The map prototype

`map.prototype.html` is a later mockup of a second Agents view, the map: the repository's files as tiles, lit by the changes in flight. Unlike the floor prototype it runs on its own: open it in a browser. The stills in `map/` show it at rest with ten and with thirty changes, with a change pointed at, and with a file's diffs open.

The files, sizes and links in it are this repository's own at the time it was made. The changes, their titles, the files they touch and every diff are invented.

Part of the page is scaffolding, not design: the heading and text above the map, the line above the map, the Group by and Changes switches, the legend and the notes under it. The mockup links files by parsed imports and sizes tiles by line count.

| Topic | Where |
|---|---|
| Groups in columns, tiles inside a group | `layout()`, `squarify()` |
| Tiles: fill, bar, count, names, marks | the tile loop in `draw()` |
| Lines between groups for a pointed-at change | `bands` in `draw()` |
| Lines two changes both edit | `clash` in `applyClock()` |
| The Running card and pointing at a change | `renderPanel()`, `markRows()`, the `panel` listeners |
| The diffs dialog | `renderDiff()`, `openDiff()` |
| Tooltip | `showTip()` |
