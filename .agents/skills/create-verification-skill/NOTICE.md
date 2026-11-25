# Notice

Adapted from `create-verification-skill` in [cursor/plugins](https://github.com/cursor/plugins), pstack 0.15.25, pinned at `182f2ce4`. MIT licence, Lauren Tan.

Changes from the original:
- the generated skill goes in `.agents/skills/verify/`, where Claude Code, Codex and OpenCode can all find it, instead of `.cursor/skills/verify-<app>/`;
- the pointer to pstack's Claude Code adapter is removed, since it isn't shipped;
- the maintenance step was already removed in factory's bundled copy;
- a last step links the new skill for Claude Code.
