## ADDED Requirements

### Requirement: The Changes tab scrolls its panes independently
The Changes tab SHALL bound the changed-files list and the diff pane to the height of the tab, so that each scrolls on its own. Scrolling the diff SHALL leave the list in view, and a list with more files than fit SHALL scroll without moving the diff. At a narrow width the list and the diff MAY stack, and each SHALL still scroll within the tab rather than the tab scrolling as a whole.

#### Scenario: A long diff scrolls beside the list
- **WHEN** the person scrolls the diff of a file with more lines than fit
- **THEN** the changed-files list stays in view and the diff scrolls

#### Scenario: Many files scroll apart from the diff
- **WHEN** the change has more files than fit in the list and the person scrolls the list
- **THEN** the list scrolls and the diff stays where it is
