## ADDED Requirements

### Requirement: The Issues view keeps both sidebars in place

When the Backlog and the Running and queue sidebars sit beside the issue detail, scrolling the detail SHALL leave both in view, and either SHALL scroll within itself when its content is taller than the view. Where the sidebars wrap under the detail, they MAY scroll with it.

#### Scenario: A long issue scrolls between fixed sidebars
- **WHEN** the person scrolls an issue whose detail is taller than the view, at a width where both sidebars sit beside it
- **THEN** the detail scrolls and the Backlog and the Running and queue sidebars stay where they are

#### Scenario: A long queue scrolls in its sidebar
- **WHEN** the queue has more entries than fit in the Running and queue sidebar
- **THEN** the sidebar scrolls within itself and the detail does not move

#### Scenario: A narrow view stacks the sidebars
- **WHEN** the view is too narrow for the Running and queue sidebar to sit beside the detail
- **THEN** it sits under the detail and scrolls with it
