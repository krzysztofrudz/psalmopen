# Operator icon actions

## Purpose

Keep frequent actions easy to recognize, reach and operate without losing space for song titles or slides when the interface language changes.

## ADDED Requirements

### Requirement: Offer only relevant actions
The operator SHALL see a consistent set of always visible, locally bundled SVG controls for applicable actions. Eye SHALL mean preview, Plus append to queue, Play publish, Pencil edit a copy, Trash remove a whole queue entry and Grip reorder. Titles SHALL be separate preview buttons. Inapplicable actions SHALL be absent and temporarily unavailable actions SHALL remain in place.

#### Scenario: Search and inspect a song
- **WHEN** a result is shown
- **THEN** its title is followed by Eye, Plus, Play and Pencil in that order
- **AND** each stored slide listed in Preview offers its title, Eye and Play only
- **AND** the add confirmation offers Eye for the added entry

#### Scenario: Arrange the queue
- **WHEN** a queue entry is shown
- **THEN** its controls are Grip, title, Eye, Play, Move earlier, Move later and Trash, in order
- **AND** each expanded slide has Grip, title, Eye, Play, Move earlier, Move later, Repeat and Skip or Include, in order
- **AND** movement uses up and down arrows, Repeat uses a loop arrow, Skip uses a circle with a slash and Include uses a check mark
- **AND** no slide offers removal, editing or adding to the queue

#### Scenario: Publish from other surfaces
- **WHEN** the operator uses the draft, Preview or footer
- **THEN** the draft's add and direct publication controls use Plus and Play, and the Preview and footer publication controls use Play
- **AND** their accessible names specify the respective draft or preview target
- **AND** Save, editing modes, the draft slide picker, Stop, live navigation and blackout remain available with their existing meanings

### Requirement: Name actions and expose localized hints
Each icon control SHALL have a localized accessible name via `aria-label` identifying its action and target, and a matching visible tooltip on pointer hover or keyboard focus. The hint SHALL be available for disabled controls, explain the reason when disabled, and remain within the window above scrollable panels. Labels SHALL update with the current language.

#### Scenario: Distinguish similar actions
- **WHEN** the operator focuses Play for a result, entry, repeated slide or preview
- **THEN** the name and tooltip distinguish starting a song, starting an entry, playing a numbered occurrence and publishing Preview
- **AND** songbook or entry position and slide ordinal disambiguate similar titles and repeated lyrics
- **AND** the graphic contributes no second name or tab stop

#### Scenario: Inspect and dismiss a hint
- **WHEN** the pointer enters the button or its graphic, or Tab focuses the button
- **THEN** one readable hint appears without changing layout, requiring a click or depending on the browser's title delay
- **AND** moving within the control or onto the hint does not flicker; leaving both hover and focus, Escape, action execution, drag start, scrolling outside the hint, resize or removing the control dismisses it
- **AND** dismissal never triggers a presentation action or steals focus

#### Scenario: Switch language with a hint visible
- **WHEN** the operator switches Polish and English or tests an expanded translation
- **THEN** accessible names, any remaining visible hint, disabled reasons, feedback and status use the current language immediately
- **AND** labels wrap inside the viewport, including long unbroken words
- **AND** action order, target dimensions, row selection, content, layout preferences and projection remain unchanged

### Requirement: Isolate activation and keyboard input
Each enabled action SHALL respond once to a single pointer activation or native keyboard activation. Disabled controls SHALL prevent invocation, dragging and shortcut fall-through. Focus, hover, pointer press alone and canceled gestures SHALL never publish. Actions SHALL never activate a neighboring title, control or enclosing panel.

#### Scenario: Use Enter and Space on a row
- **WHEN** the operator uses Enter or Space on a title, Eye, Plus, Play, Pencil, Trash or slide edit control
- **THEN** only that control acts once, even with a different publishable preview
- **AND** holding the key cannot repeat the action or publish the preview

#### Scenario: Retain shortcut boundaries
- **WHEN** the operator types, composes text, uses a control that consumes the key, or focuses an audience window
- **THEN** no workspace shortcut fires
- **AND** outside consuming controls the existing unmodified Left, Right, Enter and B shortcuts retain live navigation, preview publication and blackout behavior

#### Scenario: Recover keyboard focus after removal
- **WHEN** the focused queue entry is removed
- **THEN** focus moves to the next surviving entry title at that position, otherwise the previous title, otherwise the queue's empty state
- **AND** focus alone neither selects nor publishes the new target

### Requirement: Reorder deliberately
Only Grip SHALL start dragging a queue entry or slide. Entry moves SHALL carry the entire group and slide moves SHALL stay within their entry. Keyboard and single-click movement SHALL be available without dragging. Reordering SHALL preserve occurrence identities, preview selection and live output.

#### Scenario: Drop a valid item
- **WHEN** an entry or slide is dragged onto another valid item of the same kind
- **THEN** a target indicator precedes a single move to the target position, before the target when moving up and after it when moving down
- **AND** no trailing click selects, publishes or removes anything

#### Scenario: Ignore canceled or invalid moves
- **WHEN** a drag is canceled, dropped outside, dropped on itself, crosses kinds or moves a slide to another entry
- **THEN** no move occurs and drag feedback clears
- **AND** workspace panel and display assignment drags remain independent

#### Scenario: Reorder without dragging
- **WHEN** the operator uses Move earlier or Move later, or focuses Grip and presses Up or Down
- **THEN** the item moves one position in its own list and focus follows it
- **AND** unavailable directions cannot move or wrap and a single-item list disables reordering

### Requirement: Keep targets legible across themes and layouts
Action targets SHALL be at least 32 × 32 logical pixels with at least 4 logical pixels between adjacent targets at all supported scales. Play SHALL have a distinct filled treatment. Preview and current playback SHALL each have a separate text and shape cue. Both palettes SHALL provide visible hover, pressed, keyboard focus and disabled states.

#### Scenario: Verify contrast and interaction
- **WHEN** Light, Dark or System resolves to either palette
- **THEN** enabled icon and focus contrast is at least 3:1 against adjacent surfaces and normal text and tooltip contrast is at least 4.5:1
- **AND** disabled actions look unavailable, expose their reason and cannot show enabled hover or pressed feedback
- **AND** Play remains identifiable even when preview and playback mark the same row

#### Scenario: Work at narrow widths and combined zoom extremes
- **WHEN** the operator resizes to 800 × 600 logical pixels, narrows a panel and changes workspace and panel scales independently from 65% to 180%
- **THEN** titles and action groups wrap without overlapping, clipping, horizontal scrolling or shrinking targets below the minimum
- **AND** all actions and focus indicators remain reachable by vertical scrolling and keyboard, including after hiding, moving and restoring panels
- **AND** control labels do not determine button width or force a layout reset; gestures and theme changes leave audience rendering unchanged
