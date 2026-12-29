# Worship Workspace

## Purpose

Give an operator an adaptable, legible workspace for preparing and running a meeting while keeping audience output independent.

## ADDED Requirements

### Requirement: Choose the operator theme
The operator SHALL be able to select Light, Dark or System from the top bar. The selection SHALL apply immediately and persist locally across launches.

#### Scenario: Switch during playback
- **WHEN** the operator changes the theme during live playback
- **THEN** Dark preserves the original colors and Light uses soft gray surfaces with readable controls, selection, focus and live status
- **AND** tile preferences, draft, queue, slide rendering, preview and audience output remain unchanged

#### Scenario: Follow system appearance
- **WHEN** the operating system changes appearance
- **THEN** System follows the change immediately and explicit Light or Dark remains fixed
- **AND** missing or invalid preferences default to Dark

### Requirement: Route physical displays in the native application
The operator SHALL be able to identify numbered monitors, assign live or preview by drag or selector, and detach or move an assignment while retaining the current slide.

#### Scenario: An assigned monitor disappears
- **WHEN** a selected external monitor disconnects
- **THEN** its assignment is retired without moving the output to the operator
- **AND** the operator must explicitly reassign the display after reconnecting

### Requirement: Zoom the complete workspace continuously
The operator SHALL be able to use a trackpad pinch to change the scale of the workspace continuously about the gesture position, without jumping between preset sizes.

#### Scenario: Pinch on the workspace
- **WHEN** the operator pinches in the workspace area outside an individual panel
- **THEN** the panels and their controls scale together while the gesture is in progress
- **AND** releasing the gesture keeps the resulting scale without snapping
- **AND** no presentation command is issued

#### Scenario: Scale without a trackpad
- **WHEN** the operator uses the workspace zoom control or reset with a mouse or keyboard
- **THEN** the workspace reaches the requested scale within its usable bounds
- **AND** the current scale is available without relying on color

### Requirement: Scale one panel independently
The operator SHALL be able to pinch over a chosen panel or use its zoom control to continuously change its size within the available workspace. Other panels SHALL adapt without changing their saved individual zoom.

#### Scenario: Pinch on the preview
- **WHEN** the operator pinches outward and then inward over the preview panel
- **THEN** it grows and shrinks continuously, and the workspace zoom stays unchanged
- **AND** adjacent panels make room without overlap or covering controls
- **AND** the preview and live content remain unchanged

### Requirement: Rearrange and restore the adaptive layout
The operator SHALL be able to move, resize, add, hide, and reopen supported panels within the workspace. The application SHALL store layout preferences locally and keep controls reachable after changes to the available display area.

#### Scenario: Arrange panels on a small display
- **WHEN** the operator reorders panels or resizes the application down to a supported small viewport
- **THEN** the panels reflow in their chosen order without becoming floating windows
- **AND** essential Play, Stop, and Blackout controls and the panel chooser are reachable
- **AND** the operation is possible without drag and drop

#### Scenario: Recover a workspace with hidden panels
- **WHEN** one or more panels are hidden, including after relaunch with every panel hidden
- **THEN** the toolbar offers a named button for each hidden panel that brings it into view
- **AND** multiple hidden panels can be restored together without resetting order, width or zoom
- **AND** panel controls have targets at least 32 logical pixels square and localized action hints on hover or keyboard focus

#### Scenario: Reopen after using a different monitor
- **GIVEN** the operator has customized panel order, size, visibility, and zoom
- **WHEN** the application is relaunched on a different screen or at a different UI scale
- **THEN** it restores the preferences and adapts the layout to the available space
- **AND** the operator can reset the workspace to its default layout

### Requirement: Isolate layout from audience output
The application SHALL keep operator layout interactions and preferences independent of the selected audience output and its scale.

#### Scenario: Rearrange during active projection
- **GIVEN** an audience frame is active on the virtual or a supported physical output
- **WHEN** the operator zooms, moves, hides, or reopens panels, or resizes the operator window
- **THEN** the audience keeps its current frame, dimensions, and blackout state
- **AND** the layout changes neither start nor stop projection
