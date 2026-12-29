# Worship Meeting Queue

## Purpose

Let an operator assemble and manually present an offline worship set through one ordered queue with clear separation between preparation and output.

## ADDED Requirements

### Requirement: Prepare and present from one offline editor
The operator SHALL be able to open a library result or enter untitled multiline text in one editor, review the entire draft and each slide, and independently save, queue or present it.

#### Scenario: Find and inspect a song
- **WHEN** the operator searches by title or lyrics without Polish diacritics and selects a match
- **THEN** its full text and individual slide previews are available without adding to the queue or changing the live frame

#### Scenario: Choose an independent draft action
- **WHEN** the operator uses Save, Add to queue or Live on a nonempty draft without a title
- **THEN** Save writes only to the local library, Add to queue appends only to the session, and Live presents only the chosen slide without saving or queueing
- **AND** subsequent editing cannot change the published content or blackout

### Requirement: Remove and move entries safely
The operator SHALL be able to drag whole entries and remove them while keeping the audience frame unchanged.

#### Scenario: Empty the queue during playback
- **WHEN** the operator removes the current entry and the remaining entries
- **THEN** the live text and mask persist, even across blackout and restore
- **AND** a new text can still be queued or explicitly published

### Requirement: Prepare meeting material offline
The operator SHALL be able to find library songs by title or lyrics, enter original text, and enter a Scripture excerpt with its reference locally.

#### Scenario: Mix songs and readings
- **WHEN** the operator finds a song and enters a text and a Scripture excerpt
- **THEN** each is available as a distinct queue entry, with its title or Scripture reference visible
- **AND** none of these preparation actions changes the audience frame

### Requirement: Arrange queue entries and their parts
The application SHALL allow the operator to reorder whole entries by drag and drop and choose the order of eligible parts inside a song, including omissions and repeats.

#### Scenario: Reorder entries and use a repeated chorus
- **GIVEN** a queue holds multiple entries, including a song with verse and chorus parts
- **WHEN** the operator changes the entry order and sets a sequence such as chorus, second verse, chorus
- **THEN** the queue displays the new order and preview follows the exact chosen sequence
- **AND** the application preserves the currently presented frame until an explicit presentation action

#### Scenario: Reorder without dragging
- **WHEN** the operator uses a keyboard-accessible move control
- **THEN** the selected entry or part moves without losing its selection or changing live output

### Requirement: Control presentation explicitly
Play SHALL send the selected preview to the active audience output. Stop SHALL clear the current output to a black frame without closing the audience window or discarding the queue. Blackout SHALL temporarily hide a live frame without stopping it.

#### Scenario: Play, mask, and stop independently
- **GIVEN** the audience shows one part and the operator previews another
- **WHEN** the operator uses Play
- **THEN** the previewed part becomes live
- **AND** blackout can mask and reveal it without resetting the cursor
- **AND** after Stop, the window stays open and clearing blackout alone does not resume a stopped frame

#### Scenario: Detect absent output
- **WHEN** the operator tries to send content with no active audience target or delivery cannot be confirmed
- **THEN** the interface distinguishes that state from confirmed presentation
- **AND** it keeps the queue and preview available

### Requirement: Show presentation status beside the queue
The workspace SHALL identify selected, live, stopped, and blacked-out states with text as well as color, including the active output target.

#### Scenario: Move the preview without going live
- **WHEN** the operator clicks an entry or part, or uses Show in preview on a queue entry
- **THEN** the working preview and the acknowledged live part are independently identifiable
- **AND** Show in preview brings the Preview panel into view, even when hidden
- **AND** the live frame and blackout remain unchanged until an explicit presentation command
- **AND** Go live is available in the Preview panel and footer and publishes the exact previewed part only if it is included in playback
