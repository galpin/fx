## Context

`Markdown` renders `marked` → DOMPurify → `dangerouslySetInnerHTML`, so React does not own the text nodes and any DOM edit is lost on re-render.

## Decisions

- **Speech**: Web Speech API. One utterance of the rendered text; `boundary` events give `charIndex`.
- **Spoken text comes from the rendered DOM**, not the markdown source: collect the container's text nodes in order, join them, and keep each node's start offset. A `charIndex` maps to a node and offset, and the word runs to the next whitespace.
- **Highlight with the CSS Custom Highlight API** (`CSS.highlights` + `Range`), named `speaking` and styled with `::highlight(speaking)` using theme tokens so it works in light and dark. It never mutates the HTML, so sanitising and re-renders are unaffected. Where the API is missing, reading still works without a highlight.
- **No boundary events** (some voices omit them): reading continues with no highlight; nothing else is faked.
- **Stop on change**: the hook cancels speech and clears the highlight on unmount, when the picked file changes, and when its text changes (a `version` re-fetch), since offsets would be stale.
- **Speed**: a Speed select (0.75×, 1×, 1.25×, 1.5×, 2×; default 1×) sets the utterance `rate`. Changing it while reading restarts the speech from the word last spoken at the new rate, since a live utterance cannot change rate. The chosen speed persists across documents.
- **Unsupported**: when `speechSynthesis` or `SpeechSynthesisUtterance` is absent the controls render disabled.
- `Markdown` accepts a ref to its container so `Spec` can pass it to the hook.
