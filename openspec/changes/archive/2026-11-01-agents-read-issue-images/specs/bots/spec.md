## ADDED Requirements

### Requirement: Issue images are given to bots as files

When factory gives a bot an issue, it SHALL download each image linked from the body or a comment, using the person's `gh` login, into a directory outside the repository, and SHALL replace the link in the text the bot gets with the local path. It SHALL NOT change the issue on GitHub. When an image cannot be downloaded, factory SHALL keep the link and add a note that it could not be read, and SHALL NOT fail the run.

#### Scenario: A screenshot in the body
- **WHEN** the triager is given an issue whose body links `https://github.com/user-attachments/assets/abc`
- **THEN** the prompt holds the path of the downloaded file in place of the link, and the issue body on GitHub is unchanged

#### Scenario: An image that cannot be fetched
- **WHEN** the download of a linked image fails
- **THEN** the prompt keeps the link and says the image could not be read, and the run goes on

#### Scenario: Every role
- **WHEN** the explorer, proposer, builder, reviewer or verifier is given an issue with an image
- **THEN** it gets the local path as the triager does
