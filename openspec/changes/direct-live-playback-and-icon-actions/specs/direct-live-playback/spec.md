# Direct live playback

## Purpose

Let an operator respond to a spontaneous cue offline while keeping preparation independent of playback and knowing which content has reached each output.

## ADDED Requirements

### Requirement: Open one working preview
Activating a title or Eye SHALL select the same preview target, reveal the Preview panel and scroll it into view. Preview SHALL update assigned preview displays only. It SHALL preserve live content, delivery, blackout, the queue, the search and any editor draft.

#### Scenario: Inspect a library result while another item plays
- **GIVEN** Preview is hidden, a dirty draft is parked and another song is live
- **WHEN** the operator activates a library title or its Eye
- **THEN** Preview shows the first nonempty stored part and a numbered list of all stored parts in playback order
- **AND** the editor stays closed, the draft remains recoverable and no discard prompt appears
- **AND** selecting another part by title or Eye shows exactly that occurrence on Preview and its assigned displays

#### Scenario: Inspect a queue entry or slide
- **WHEN** the operator activates a queue entry title or Eye
- **THEN** its slides expand and Preview retains the selected slide if it already belongs to that entry, including a skipped slide
- **AND** otherwise Preview selects the first included slide in current order, falling back to the first slide if all are skipped
- **AND** a slide title or Eye always selects that exact occurrence, including a skipped one

#### Scenario: Select another source while a library preview is loading
- **WHEN** a later preview selection succeeds before an earlier read returns
- **THEN** only the latest selection can update the panel, selection, focus and assigned preview displays
- **AND** a late error cannot displace the new selection or show a stale warning

### Requirement: Play a stored song directly
One activation of library Play SHALL immediately request publication of the first nonempty stored part by song identity. Play on a stored part SHALL start at that occurrence. Both SHALL use the song's own sequence, independent of queue capacity, editor settings and preview selection, without opening Preview, editing, saving, enqueueing or prompting.

#### Scenario: Go live from search with no prepared song
- **GIVEN** an empty or full queue, hidden Preview and a parked draft
- **WHEN** the operator presses Play on one of two same-title results
- **THEN** the chosen record becomes current at its first part with no intermediate or blank frame
- **AND** search, draft, queue, working preview, panel visibility and display assignments stay unchanged

#### Scenario: Navigate a stored sequence
- **GIVEN** a stored sequence with repeated parts, interior blank lines and a long part
- **WHEN** the operator plays its second occurrence and uses Previous and Next
- **THEN** playback follows stored order and boundaries, retaining identical occurrences separately
- **AND** neither end wraps or continues into the queue, even after queue edits or a new search

### Requirement: Play a queue entry or slide directly
One activation of entry Play SHALL publish the first included slide in that entry's current order. Slide Play SHALL publish exactly the addressed included slide. Both SHALL work independently of the working preview, preserve panel visibility and selection, and require no confirmation.

#### Scenario: Play a collapsed entry with a skipped introduction
- **GIVEN** another item is previewed and the target entry starts with a skipped slide
- **WHEN** the operator activates entry Play
- **THEN** the first included slide becomes current without expanding or previewing the entry
- **AND** live navigation follows the queue across entries, skipping omitted slides without wrapping

#### Scenario: Distinguish entry restart from playing a repeated slide
- **GIVEN** a later occurrence in an entry is previewed
- **WHEN** the operator plays that entry
- **THEN** playback starts at the first included occurrence while the later preview remains selected
- **AND** Play on the later slide then publishes its exact occurrence, even if its text matches the first

#### Scenario: No eligible slide
- **WHEN** one slide or every slide of an entry is skipped
- **THEN** the skipped slide's Play is disabled and an otherwise ready entry can play only if at least one included slide remains
- **AND** skipped slides remain previewable and can be included again
- **AND** a stale publication attempt cannot substitute another entry or publish a skipped slide

### Requirement: Publish the exact preview
Preview Play, footer Play and the eligible Enter shortcut SHALL publish the same working preview, even when its source is hidden or filtered out. Empty, unresolved and skipped previews SHALL disable all three paths. The editor SHALL retain its independent slide picker and publication action.

#### Scenario: Prepare one cue and play another
- **GIVEN** stored song A part 2 is previewed
- **WHEN** the operator plays queue entry B directly, changes search, navigates live and then publishes the preview
- **THEN** A part 2 becomes current in A's stored sequence and the queue is unchanged
- **AND** the same sequence of actions with a queued preview returns playback to the exact queued slide

#### Scenario: Prevent accidental fallback
- **WHEN** Preview is empty, loading or shows a skipped slide
- **THEN** Preview Play, footer Play and Enter issue no publication and the reason is visible
- **AND** valid direct row actions remain independent of preview eligibility

#### Scenario: Present an editor draft
- **WHEN** the operator plays a chosen draft slide and then edits the draft
- **THEN** the published sequence retains the chosen text, slide boundaries and Scripture reference
- **AND** the shared preview stays selected and footer Play still targets it

### Requirement: Prepare and remove material without publishing
Adding, editing, saving, moving, repeating, skipping, including and removing material SHALL preserve the current audience frame, frame revision, delivery, playing state and mask. These actions SHALL leave the working preview on the same identity while it exists. No preparation action SHALL implicitly start or stop output.

#### Scenario: Add one or more copies
- **WHEN** Plus is activated on a result or a prepared draft
- **THEN** one whole entry is appended per accepted activation with fresh identities, using stored parts or prepared draft slides respectively
- **AND** even the first addition to an empty queue leaves an empty or library preview unchanged
- **AND** localized inline feedback offers Eye to preview the newly added entry explicitly

#### Scenario: Protect an unsaved draft
- **WHEN** Pencil opens a library result
- **THEN** the existing editor opens an editable copy using its normal import and save rules
- **AND** only replacing unsaved work requires the existing inline discard choice; Cancel preserves the draft and Discard replaces it only after a successful read
- **AND** title, Eye, Play, Plus, Trash and reordering require no confirmation

#### Scenario: Change the order while presenting
- **WHEN** entries or parts move, a slide is repeated, or the live slide is skipped
- **THEN** current and selected identities survive; Repeat appends a distinct included occurrence to that entry
- **AND** the next live navigation uses the revised order from the current occurrence, skipping omitted destinations
- **AND** skipping the preview disables its publication until included again

#### Scenario: Remove a previewed or playing entry
- **WHEN** Trash removes one whole queue entry
- **THEN** the stored song and any other copies remain intact
- **AND** a removed preview is cleared on all preview surfaces, with publication disabled until a new explicit selection
- **AND** a removed current slide remains as a detached frame with navigation disabled, even with an empty queue, through blackout and restore
- **AND** its former row marker never transfers to another copy

### Requirement: Respect playback and output controls
Every publication SHALL set playback to playing, preserve blackout and reuse the existing audience routes. It SHALL neither open nor reassign outputs. Stop SHALL keep outputs open, clear live outputs to black, retain blackout and preview, disable live navigation and clear current item indicators.

#### Scenario: Publish under blackout and stop
- **GIVEN** blackout is active
- **WHEN** the operator plays a new item
- **THEN** the live monitor and audience stay black until Restore reveals that item
- **AND** Stop followed by Restore alone stays black; only a new publication resumes playback

#### Scenario: Play with no active audience
- **WHEN** the operator plays with only preview routes, no route or unavailable output
- **THEN** the current live source changes locally, with no claim of audience delivery
- **AND** explicitly opening or assigning a live output presents the latest state including Stop or blackout
- **AND** disconnecting a physical target retires its assignment until explicit reassignment

#### Scenario: Intervene during a slow library read
- **GIVEN** a library publication is awaiting local storage
- **WHEN** the operator presses Stop before the read completes
- **THEN** playback stops immediately and the late result cannot restart it, even if playback was stopped when the request began
- **AND** in a separate run, enabling blackout during the read immediately masks the previous frame and keeps the eventual new frame masked until Restore

### Requirement: Identify the current occurrence and its delivery
The operator SHALL see distinct localized text and visual indicators for preview and current playback. Current markers SHALL follow the authoritative source and occurrence. The persistent status SHALL name the current item, part and per-target delivery. Only acknowledgements for the current frame and active live target SHALL count as delivery.

#### Scenario: Same text in several places
- **WHEN** one stored occurrence, queued copy or repeated slide is current
- **THEN** only its matching visible source row and exact visible slide carry the current marker, independently of selection
- **AND** filtering or collapsing the row leaves status available and restoring it restores the correct marker
- **AND** a draft or removed frame has its own status without marking a matching library or queue row

#### Scenario: Wait for delivery and track partial delivery
- **GIVEN** virtual and physical live targets and a separate preview display
- **WHEN** a new frame is accepted
- **THEN** status shows waiting until a current live target acknowledges, partial delivery while only some acknowledge and live delivery when all acknowledge
- **AND** preview acknowledgements, stale responses, previous instances and previous frame confirmations cannot count
- **AND** blackout, stopped playback and absent outputs never appear as visible live content, even after acknowledgement of a black frame

### Requirement: Handle failed or repeated actions safely
Invalid or missing targets, unreadable songs, empty sequences and capacity errors SHALL leave committed state unchanged and report a localized inline error. The operator SHALL be able to retry explicitly. Pending or failed actions SHALL never trigger automatic replay or publication of a fallback.

#### Scenario: Reject invalid input
- **WHEN** a preview read fails, a slide disappears, a song has no usable parts or Plus exceeds queue capacity
- **THEN** the previous valid preview, queue, draft, live sequence and mask remain intact
- **AND** the affected action becomes usable again when its preconditions hold

#### Scenario: Serialize activation and reconcile uncertain completion
- **WHEN** an activation repeats while its mutation is pending or its response is lost
- **THEN** no duplicate mutation is sent and an uncertain result is reconciled from authoritative state before another mutation
- **AND** stale responses cannot roll back newer state or falsely confirm delivery
- **AND** playing an already playing identical target in the same sequence leaves its frame revision and confirmation intact
