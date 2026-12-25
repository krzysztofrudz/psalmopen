# Virtual Audience Display

## Purpose

Let operators and developers rehearse the audience view and its controls on a computer without a connected external display.

## ADDED Requirements

### Requirement: Select virtual projection with one physical screen
The desktop application SHALL offer **Virtual Audience Display** in the **Audience display** selector and open it only when the operator explicitly starts projection to that target. The operator panel SHALL indicate when the virtual target is in use, and the audience content SHALL remain free of simulation labels.

#### Scenario: Start a rehearsal without a projector
- **GIVEN** only the operator's physical display is available
- **WHEN** the operator selects **Virtual Audience Display** and starts projection
- **THEN** a separate audience window opens and the operator panel remains usable
- **AND** the operator panel identifies the output as a simulation
- **AND** the rendered audience view contains no simulation indicator

### Requirement: Scale the virtual audience canvas proportionally
The virtual audience window SHALL present a 1920 × 1080 logical canvas that fits inside the resizable window without cropping or stretching, with black padding where the window has a different aspect ratio.

#### Scenario: Resize the rehearsal window
- **WHEN** the operator makes the virtual window wider or taller than 16:9
- **THEN** the complete audience view remains visible with a 16:9 aspect ratio
- **AND** the unused window area is black

### Requirement: Rehearse with the existing live controls
The virtual audience window SHALL reflect the same live slides, blackout state, and explicitly enabled recognition captions as a physical audience display.

#### Scenario: Preview and publish a slide
- **WHEN** the operator changes the preview during a rehearsal
- **THEN** the virtual window continues to show the current live output
- **AND** explicitly publishing the previewed slide makes it live

#### Scenario: Suspend and restore the active output
- **GIVEN** a slide or an enabled recognition caption is visible in the virtual window
- **WHEN** the operator blacks out the output
- **THEN** the whole audience window is black
- **AND** restoring output shows the current slide or caption according to the same rules as physical projection

### Requirement: Close the rehearsal window independently
Closing the virtual audience window SHALL end virtual output without closing the operator panel, resetting the presentation session, or starting projection on another target.

#### Scenario: Close and reopen the virtual audience window
- **WHEN** the operator closes the virtual audience window
- **THEN** the operator panel stays open and indicates that projection is stopped
- **AND** explicitly starting virtual output again restores the current session state

### Requirement: Keep virtual and physical display events separate
Physical display changes SHALL NOT interrupt virtual projection, and adding the virtual target SHALL NOT change physical target eligibility or physical disconnect and resume behavior.

#### Scenario: Physical display changes during a rehearsal
- **WHEN** a physical display is connected or removed during virtual projection
- **THEN** the physical entries update in the selector
- **AND** the virtual output remains active

#### Scenario: Physical output is disconnected
- **GIVEN** live output is on a physical audience display
- **WHEN** that physical display is removed
- **THEN** no virtual output opens automatically
- **AND** the application requires operator action to resume projection on an eligible target
