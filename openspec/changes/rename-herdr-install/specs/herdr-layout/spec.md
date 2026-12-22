## RENAMED Requirements

- FROM: `### Requirement: fx herdr installs them by copying`
- TO: `### Requirement: fx herdr install installs them by copying`

- FROM: `### Requirement: fx herdr upgrades without losing the person's edits`
- TO: `### Requirement: fx herdr install upgrades without losing the person's edits`

- FROM: `### Requirement: fx herdr merges the layout's keys`
- TO: `### Requirement: fx herdr install merges the layout's keys`

## MODIFIED Requirements

### Requirement: fx herdr install installs them by copying

`fx herdr install` SHALL copy the mod into `mods/fx-stack/` and the layout into `layouts/fx.json` of herdr's folder (`$HERDR_APP_HOME`, by default `~/.config/herdr-app`), never linking them, and SHALL then run `herdr-app check` on the installed mod. It SHALL refuse, saying what to do, when `jq` or `herdr-app` is missing or herdr-app is older than the mod's `herdr_app`. `fx herdr` without a subcommand SHALL print the usage and install nothing.

#### Scenario: First install
- **WHEN** the person runs `fx herdr install` and herdr's folder has no `fx` layout or `fx-stack` mod
- **THEN** both are copied there and `herdr-app check` runs on the mod

#### Scenario: Old herdr-app
- **WHEN** herdr-app is older than the mod's `herdr_app`
- **THEN** `fx herdr install` refuses and says to update herdr, and copies nothing

#### Scenario: No subcommand
- **WHEN** the person runs `fx herdr`
- **THEN** it prints the usage and copies nothing

### Requirement: fx herdr install upgrades without losing the person's edits

`fx herdr install` SHALL compare layouts ignoring what the mod rewrites: `hidden`, `size`, `background` and `border` on nodes whose id starts with `fx-`, and the children of `fx-detail`. It SHALL keep the layout it last installed under `$FX_HOME/herdr/`. An installed layout that matches the shipped one SHALL be left as it is; one that matches the last installed one SHALL be replaced; any other SHALL be left, and `fx herdr install` SHALL exit 3 saying the person changed it, unless run with `--replace`.

#### Scenario: Rerun
- **WHEN** the person runs `fx herdr install` twice, and the mod has hidden a card in between
- **THEN** the second run changes no file

#### Scenario: Upgrade
- **WHEN** the plugin ships a new layout and the installed one is the one fx last installed
- **THEN** `fx herdr install` replaces it

#### Scenario: The person edited the layout
- **WHEN** the installed layout differs from both the shipped and the last installed one
- **THEN** `fx herdr install` exits 3 and leaves it, and `fx herdr install --replace` replaces it

### Requirement: fx herdr install merges the layout's keys

`fx herdr install` SHALL set the `layout:fx` section of herdr's `keys.json` to the shipped one and leave every other section as it was. It SHALL not write the file when the section already matches.

#### Scenario: The person's own keys
- **WHEN** `keys.json` has `global` and `terminal` sections
- **THEN** after `fx herdr install` they are unchanged and `layout:fx` is the shipped section

### Requirement: The mod finds fx's folder

When `FX_HOME` is set, `fx herdr install` SHALL write it into the installed layout as the `fx_home` prop of the `fx-top` block, and the mod SHALL read cost files from there, and from `~/.fx` when it is absent.

#### Scenario: FX_HOME set
- **WHEN** the person runs `fx herdr install` with `FX_HOME=/data/fx`
- **THEN** the installed layout's `fx-top` props have `"fx_home": "/data/fx"`
