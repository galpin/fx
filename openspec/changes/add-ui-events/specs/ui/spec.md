## ADDED Requirements

### Requirement: The event stream

`GET /api/events` SHALL respond with Server-Sent Events. On connect it SHALL send the project's last fifty records from the event log, oldest first, then every record appended to the log after that, from any `fx` process. Each record SHALL be one `data:` line holding its JSON, with the log offset it ends at as its `id`. A reconnect that sends `Last-Event-ID` SHALL resume after that offset without the history. It SHALL send a comment line at least every fifteen seconds while idle, and SHALL end when the client goes away or `fx ui` stops. The stream SHALL NOT block other requests.

#### Scenario: A reconnect
- **WHEN** the stream drops and the browser reconnects with the id of the last record it had
- **THEN** it receives only the records appended since, none twice

#### Scenario: A record lands
- **WHEN** another `fx` process appends a record for this project
- **THEN** every open stream receives it within a second

#### Scenario: Another project
- **WHEN** a record for another project is appended
- **THEN** the stream does not send it

### Requirement: The Activity pane

The page SHALL keep the event stream open and SHALL refetch issues after events arrive. It SHALL show the events in an Activity pane, newest first, each with its time, the issue's number and title, a short line for what happened, and a dot that uses the signal colour only when the event is a stop that needs the person. The header's activity toggle SHALL show the count of events received since the pane was last open, and `A` SHALL toggle the pane. The pane SHALL dock at the right and SHALL overlay the content on narrow windows.

#### Scenario: Unseen events
- **WHEN** two events arrive while the pane is closed
- **THEN** the toggle shows 2, and opening the pane clears it
