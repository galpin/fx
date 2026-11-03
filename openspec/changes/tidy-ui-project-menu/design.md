## Decisions

- The menu sits in a wrapper at `left-4 top-4` around the 32px mark, so `top-12` puts its top edge at 64px and its left edge at 16px, matching the Running card's `left-4 top-16`. Width comes from a `view` prop passed from `Views` to `Project`: `w-[320px]` on Agents, `w-[268px]` on Issues.
- Agents gets a `menuOpen` prop from App (which already holds `projectOpen`). The Running `nav` gets `t-ui transition-opacity`, plus `opacity-0 pointer-events-none` while open. Use `inert` as well so keyboard focus cannot reach a hidden card.
- Issues: the Backlog column is at least 300px wide with a 16px gutter, so 268px fits; verify in the browser.
