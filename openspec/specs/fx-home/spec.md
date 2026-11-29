# fx-home Specification

## Purpose
TBD - created by archiving change rename-to-fx. Update Purpose after archive.

## Requirements

### Requirement: Worktrees live under fx's home

fx SHALL make each issue's worktree at `<home>/<owner>__<repo>/worktrees/<issue>`, where `<home>` is `FX_HOME` when it is set and `~/.fx` otherwise. fx SHALL NOT read `FACTORY_HOME` or look in `~/.factory`.

#### Scenario: Default home
- **WHEN** `FX_HOME` is unset and the person starts issue 12 of galpin/fx
- **THEN** its worktree is `~/.fx/galpin__fx/worktrees/12`

#### Scenario: FX_HOME moves it
- **WHEN** `FX_HOME` is `/work/fx` and the person starts issue 12 of galpin/fx
- **THEN** its worktree is `/work/fx/galpin__fx/worktrees/12`

#### Scenario: The old setting is ignored
- **WHEN** `FACTORY_HOME` is set and `FX_HOME` isn't
- **THEN** fx makes the worktree under `~/.fx`
