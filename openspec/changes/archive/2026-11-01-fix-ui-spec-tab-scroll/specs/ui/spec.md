## ADDED Requirements

### Requirement: The Spec tab scrolls its panes independently
The Spec tab SHALL bound the document list and the document body to the height of the tab, so that each scrolls on its own, as the Changes tab does. Scrolling the body SHALL leave the list in view, and a list with more documents than fit SHALL scroll without moving the body. At a narrow width the list and the body MAY stack.

#### Scenario: A long document scrolls beside the list
- **WHEN** the person scrolls the body of a document taller than the tab
- **THEN** the document list stays in view and the body scrolls

#### Scenario: Many documents scroll apart from the body
- **WHEN** the change has more documents than fit in the list and the person scrolls the list
- **THEN** the list scrolls and the body stays where it is
