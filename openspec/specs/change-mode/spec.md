# change-mode Specification

## Purpose
Lets the person choose, per issue or per repository, whether a change is planned with OpenSpec or built with pstack's poteto mode.

## Requirements

### Requirement: The person chooses the mode

`fx:go <issue> --openspec` and `fx:go <issue> --poteto` SHALL choose the mode for that issue. `git config fx.mode` SHALL set the default, `openspec` or `poteto`. A flag SHALL win over the setting. With neither, the `openspec` folder SHALL decide, as `openspec-optional` describes. A mode chosen by a flag SHALL hold for the issue when `fx:go` starts it again without a flag.

#### Scenario: Flag chooses poteto
- **WHEN** the repository has an `openspec` folder, triage said `spec: yes`, and the person runs `fx:go 43 --poteto`
- **THEN** the change agent starts in poteto mode and writes no proposal

#### Scenario: Setting chooses poteto
- **WHEN** `fx.mode` is `poteto` and the person runs `fx:go 43`
- **THEN** the change agent starts in poteto mode

#### Scenario: Flag wins over the setting
- **WHEN** `fx.mode` is `poteto`, the repository has an `openspec` folder, triage said `spec: yes`, and the person runs `fx:go 43 --openspec`
- **THEN** the change agent writes a proposal and waits for approval

#### Scenario: Started again
- **WHEN** issue 43 was started with `--poteto`, its agent closed, and the person runs `fx:go 43`
- **THEN** the change agent starts in poteto mode again

#### Scenario: Unknown setting
- **WHEN** `fx.mode` is set to anything but `openspec` or `poteto`
- **THEN** `fx:go` fails and says which values `fx.mode` takes

#### Scenario: Both flags
- **WHEN** the person passes both `--openspec` and `--poteto`
- **THEN** `fx:go` fails with its usage

### Requirement: Poteto mode builds without a proposal

In poteto mode, the change agent SHALL follow pstack's `poteto-mode` skill, which picks its own playbook for the issue, in place of proposing and building. It SHALL write no proposal and wait for no approval, whatever triage's `spec:` line says. fx's rules SHALL win where poteto-mode differs: the agent doesn't wait for confirmation, pushes its branch and opens the draft pull request without asking, opens it with fx's step rather than the playbook's, runs `no-comments` and `unslop` before review, asks for `fx:review`, and follows fx's review loop.

#### Scenario: Poteto change reaches review
- **WHEN** a change agent in poteto mode has built and tidied its change
- **THEN** it pushes its branch, opens a draft pull request ending `Fixes #<issue>` without asking, and runs `fx.sh review <issue>`

#### Scenario: Specs left alone
- **WHEN** a poteto-mode change in an OpenSpec repository alters specified behaviour
- **THEN** the change adds no OpenSpec change and leaves `openspec/specs/` as it is

### Requirement: fx:check lists poteto-mode when it is the default

`fx:check` SHALL list pstack's `poteto-mode` skill among the skills fx needs when `fx.mode` is `poteto`, and not otherwise.

#### Scenario: Poteto default
- **WHEN** `fx.mode` is `poteto` and the person runs `fx:check`
- **THEN** its table has a `poteto-mode` row from pstack
