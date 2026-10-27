## ADDED Requirements

### Requirement: The add bar

The header SHALL show a **+** button before the terminal toggle, titled `Add (N)`. The button and the `N` key, which SHALL NOT fire while typing, SHALL open an add bar over the Issues and Agents views. The bar SHALL have one field with an **Add** chip. Enter on non-blank text SHALL split it into a title and body as `fx add` does, post to `/api/issues`, then post to `/api/issues/:n/triage`, clear the field and keep the bar open. Esc SHALL close the bar. Under the field the bar SHALL list the issues added since it opened, each with its number and title and "Triaging…" until the verdict lands, then the triager's title and its kind or stage. A failed add or triage SHALL show its error on that row. The list SHALL live only in the page. Enter SHALL add only while the Add chip shows. `⌘K` SHALL be reserved in the keymap and SHALL open nothing.

#### Scenario: Open and add
- **WHEN** the person presses `N` in either view, types an idea and presses Enter
- **THEN** the bar stays open with an empty field, lists the idea with its issue number and "Triaging…", and when triage ends shows the triager's title and kind or stage

#### Scenario: Several in a row
- **WHEN** the person adds a second idea while the first is triaging
- **THEN** both are listed and each shows its own verdict when it lands

#### Scenario: Typing N
- **WHEN** the person types `n` in the bar's field
- **THEN** the letter is typed and no second bar opens

#### Scenario: Close
- **WHEN** the person presses Esc in the bar and opens it again
- **THEN** the bar closes and the list of added issues is empty

#### Scenario: Triage fails
- **WHEN** triage of an added idea fails
- **THEN** its row shows the error and the issue stays filed

#### Scenario: Reserved key
- **WHEN** the person presses `⌘K`
- **THEN** nothing opens
