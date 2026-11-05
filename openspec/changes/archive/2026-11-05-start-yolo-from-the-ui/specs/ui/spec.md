## ADDED Requirements

### Requirement: Start a yolo change from the UI

`POST /api/issues/:n/yolo` SHALL start issue #n as a yolo change, as `fx go <n> --yolo` does, and answer when the change has started. It SHALL refuse an issue that has a live change, with the message the CLI gives, and a parent issue, as the queue route does, and in both cases SHALL start nothing. It SHALL NOT wait for the concurrency limit.

#### Scenario: An issue with no live change
- **WHEN** `POST /api/issues/12/yolo` is called and #12 has no live change
- **THEN** a change starts for #12 whose `started` event has `yolo` true

#### Scenario: An issue with a live change
- **WHEN** `POST /api/issues/12/yolo` is called and #12 has a live change
- **THEN** the response is an error and no event is appended

### Requirement: Yolo changes are marked

`GET /api/issues` rows and `GET /api/runs` rows SHALL carry `yolo`, true when the `started` event of the issue's current change has `yolo` true and false otherwise. The page SHALL mark a yolo change in the Issues list and reader, Running, the agent panel and the workspace header, and SHALL NOT mark any other change. The activity feed SHALL show a `started` event with `yolo` true as "started (yolo)".

#### Scenario: A yolo change in the lists
- **WHEN** #12's current change started with `yolo` true
- **THEN** its row in both routes has `"yolo": true` and the page shows the mark wherever it shows #12

#### Scenario: The started line
- **WHEN** a `started` event with `yolo` true reaches the feed
- **THEN** the line reads "started (yolo)"

### Requirement: Yolo action in the Issues reader

The reader SHALL show a Yolo action beside Queue and Triage on an open issue that has no live change, is not queued and is not a parent. Using it SHALL post to the yolo route, and a failure SHALL show its error in the page's error line.

#### Scenario: Pressing Yolo
- **WHEN** the person presses Yolo on #12
- **THEN** the page posts to `issues/12/yolo` and refetches the issues

#### Scenario: A live change
- **WHEN** #12 has a live change
- **THEN** the reader shows no Yolo action
