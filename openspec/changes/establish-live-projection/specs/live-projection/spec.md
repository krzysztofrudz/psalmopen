# Live Projection

## Purpose

Let an operator present prepared slides on an external display while keeping the operator workspace separate and manual controls available during service outages.

## ADDED Requirements

### Requirement: Select an independent audience display
The desktop application SHALL allow the operator to select an external display for fullscreen audience output while keeping the operator workspace on a separate display.

#### Scenario: Start projection on an external display
- **GIVEN** the operating system exposes a separate external display
- **WHEN** the operator selects that display and starts projection
- **THEN** the audience output fills the selected display without window chrome or operator controls
- **AND** the operator workspace remains usable on its own display

#### Scenario: No independent external display
- **WHEN** the operator attempts to start projection and no independent external display is available
- **THEN** the application explains that a separate display in extended desktop mode is required
- **AND** it does not open audience output on the operator's display

### Requirement: Keep the preview separate from live output
The application SHALL keep changes to the operator preview off the audience display until the operator explicitly publishes the previewed slide.

#### Scenario: Preview and publish a different slide
- **GIVEN** a slide is live on the audience display
- **WHEN** the operator previews another slide
- **THEN** the audience display continues to show the live slide
- **AND** the previewed slide becomes live only when the operator publishes it

### Requirement: Maintain manual control during service outages
Once a session is prepared, the operator SHALL be able to publish and navigate prepared slides, black out the audience output, and restore it without network access or an available library backend or recognition service.

#### Scenario: Auxiliary services become unavailable
- **GIVEN** a prepared session is live
- **WHEN** the connection is lost or the library backend or recognition service becomes unavailable
- **THEN** the audience output remains unchanged until the operator acts
- **AND** the operator can still navigate the prepared slides, black out the output, and restore it

#### Scenario: Restore output after a blackout
- **GIVEN** a slide is live
- **WHEN** the operator blacks out the audience output
- **THEN** the selected display shows a black frame while the operator workspace remains usable
- **AND** restoring the output shows the current live slide

### Requirement: Resume explicitly after losing the audience display
If the selected display is disconnected, the application SHALL stop audience output, notify the operator, preserve the current live slide and blackout state, and resume only on an explicit operator action with an eligible display selected.

#### Scenario: Audience display disconnects and reconnects
- **GIVEN** a prepared session is live on an external display
- **WHEN** that display disconnects
- **THEN** the output does not move to another display
- **AND** the operator is notified that projection is disconnected
- **AND** reconnecting the display does not automatically restart the output
- **AND** when the operator resumes, the selected display shows the retained slide or remains black if blackout was active
