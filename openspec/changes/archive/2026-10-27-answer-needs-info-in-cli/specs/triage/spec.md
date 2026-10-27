## ADDED Requirements

### Requirement: Answer needs info questions

After a `needs info` verdict with questions, in a terminal, `fx triage` SHALL ask each question in turn only when one issue number was given. A question with options SHALL show them numbered, mark the recommended one, and take a number; a question without options SHALL take one line of text. Every prompt SHALL offer **later**, which stops asking, posts nothing, and leaves the verdict and labels as triage set them. When every question is answered, fx SHALL post the answers as one comment naming each question with its answer, without the factory signature so triage counts it as the person's words, and SHALL triage the issue again and show the new verdict. A new `needs info` verdict SHALL ask again. With several issue numbers, with `--all`, or without a terminal, it SHALL NOT ask.

#### Scenario: Answer by choosing
- **WHEN** triage is needs info with a question offering options and the person picks one, and answers the rest
- **THEN** fx posts one comment with each question and its answer, then triages the issue again without another command

#### Scenario: An open question
- **WHEN** a question has no options
- **THEN** fx takes one typed line as its answer

#### Scenario: Later
- **WHEN** the person chooses later at any prompt
- **THEN** fx posts nothing and the issue stays needs info

#### Scenario: No terminal
- **WHEN** `fx triage 12` is piped and the verdict is needs info
- **THEN** fx prints the verdict, asks nothing, and exits `0`
