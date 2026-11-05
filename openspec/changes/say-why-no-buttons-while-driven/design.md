## Decision

`AgentPanel.tsx` exports a small `DrivenNote` component rendering the muted line (`text-muted-foreground text-[13px]`). `Actions` returns it when `run.driven && run.stop`, null when driven with no stop. `Workspace` renders the same component in the footer row in place of the button when `run.driven && run.stop`. The existing `asking` and `action` logic is unchanged, so the Question tab stays hidden while driven.
