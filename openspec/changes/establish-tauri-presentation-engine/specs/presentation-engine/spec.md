# Presentation Engine

## Purpose

Let an operator rehearse and control a presentation offline on a single computer, with an independent audience view and no need for a projector or library service.

## ADDED Requirements

### Requirement: Prepare an offline sample session
The application SHALL initialize one in-memory presentation session with a bundled sample deck and keep it available for the lifetime of the running application.

#### Scenario: Start offline without an audience window
- **GIVEN** the application is started offline with no external display or library service
- **THEN** the operator sees the sample deck, with its first slide selected in preview and set as the current live slide
- **AND** virtual output is stopped and blackout is off

#### Scenario: Restart the application
- **WHEN** the operator quits and relaunches the application
- **THEN** a fresh sample session starts with the default state

### Requirement: Separate preview from live output
The application SHALL let the operator preview slides without changing the current live slide until an explicit live action.

#### Scenario: Preview and publish another slide
- **GIVEN** slide 1 is live and virtual output is active
- **WHEN** the operator selects slide 3 in the slide list
- **THEN** the preview shows slide 3 while the live monitor and audience still show slide 1
- **AND** explicitly publishing the preview sets slide 3 as the current live slide

#### Scenario: Navigate live slides within the deck
- **WHEN** the operator uses Previous or Next
- **THEN** the current live slide moves by one in the chosen direction while the preview selection stays unchanged
- **AND** navigation at either end leaves the live slide in place without wrapping

### Requirement: Black out and restore audience output
The application SHALL let the operator independently black out and restore the live output, while keeping the preview usable.

#### Scenario: Change the live slide while blacked out
- **GIVEN** virtual output is active and blackout is enabled
- **WHEN** the operator publishes or navigates to another slide
- **THEN** the audience view and live monitor remain black while the operator can still preview slides and see the blackout status
- **AND** restoring output shows the latest live slide

### Requirement: Control the virtual audience window explicitly
The application SHALL open at most one resizable Virtual Audience Display on explicit operator action, with the simulation status shown only in the operator interface.

#### Scenario: Rehearse on one display
- **WHEN** the operator opens Virtual Audience Display
- **THEN** a separate audience window is shown and the operator workspace remains usable
- **AND** the audience content has no controls, simulation labels, or preview
- **AND** another open request while opening or active does not create a second audience window

#### Scenario: Close and reopen during the same session
- **WHEN** virtual output is stopped or its window is closed
- **THEN** the operator stays open, indicates that output is stopped, and retains the preview, live slide, and blackout
- **AND** explicitly reopening shows the latest live slide, or stays black if blackout is active, without briefly showing a stale slide

#### Scenario: Recover from a failed open
- **WHEN** the virtual window fails to open or initialize
- **THEN** the operator sees that output is unavailable, retains the session, and can retry explicitly

### Requirement: Fit the presentation canvas proportionally
The audience view SHALL center a 1920 × 1080 logical canvas within the available content area and scale both axes equally.

#### Scenario: Resize a wide or tall audience window
- **WHEN** the operator resizes the window to an aspect ratio other than 16:9
- **THEN** the full canvas remains visible without stretching or cropping
- **AND** any unused area is black

### Requirement: Keep the presentation views synchronized
The live monitor and audience view SHALL converge on the latest authoritative presentation state and SHALL ignore stale or duplicate revisions.

#### Scenario: Receive a newer update before an older snapshot
- **WHEN** a newer update arrives before an older snapshot or command response
- **THEN** the view shows the newer state and does not revert when it receives the older one

#### Scenario: Recover authoritative state
- **WHEN** a presentation window initializes or retries synchronization
- **THEN** it loads the current state and applies newer updates without depending on notifications sent before it was opened

### Requirement: Provide operator keyboard shortcuts
The operator interface SHALL offer documented, window-local shortcuts for live navigation, publication, and blackout.

#### Scenario: Operate the live output with the keyboard
- **GIVEN** focus is in the operator workspace outside controls that consume the key
- **WHEN** the operator presses Left, Right, Enter, or B
- **THEN** the action is Previous live, Next live, Publish preview, or toggle blackout, respectively
- **AND** holding a key does not repeat the action

#### Scenario: Preserve editing and ordinary keyboard interaction
- **WHEN** the audience window has focus, or a focused operator control consumes the key
- **THEN** the shortcut does not trigger a projection action

### Requirement: Offer Polish and English operator UI
The application SHALL offer Polish and English interface strings for operator controls, statuses, and errors without translating the slide content.

#### Scenario: Switch operator language during rehearsal
- **WHEN** the operator changes the interface language in an active session
- **THEN** operator labels, feedback, and shortcut help update without restarting output
- **AND** preview, live slide, blackout, and audience content remain unchanged
