# Desktop runtime delta

## ADDED Requirements

### Requirement: Preserve the running presentation across virtual output failures
The application SHALL retain the queue, Preview, Live position, playback state and blackout when virtual output closes or fails. Only the current instance at the current Live frame revision SHALL establish readiness or confirm delivery.

#### Scenario: An opening window never becomes ready
- **GIVEN** virtual output has been created but has not reported readiness
- **WHEN** the ten-second readiness timeout expires while that instance is still opening
- **THEN** output becomes unavailable without confirming a frame or resetting the presentation
- **AND** an explicit retry can show the latest Live frame, black when stopped or masked

#### Scenario: A replacement opens while callbacks are pending
- **WHEN** a retired instance reports readiness, closes or times out after a replacement starts opening
- **THEN** the replacement remains unaffected and unconfirmed
- **AND** readiness for an older frame of the replacement cannot reveal stale content

#### Scenario: Stop output during creation
- **WHEN** the operator turns off virtual output before its window finishes opening
- **THEN** late creation cannot reveal a window, reactivate output or change playback
- **AND** a later explicit start after creation settles opens at most one audience window

### Requirement: Match physical delivery to the current display mode
Each assigned output SHALL use the same positive logical dimensions for operator inspection and projection. A receipt SHALL count only for the current assignment, role, content revision and display mode generation. A committed physical size or scale change SHALL invalidate its receipt even if logical dimensions repeat. An older refresh SHALL NOT undo a newer observation of the same assignment.

#### Scenario: An older mode refresh completes last on the same assignment
- **GIVEN** two overlapping refreshes A then B observe different new modes for the same assigned output
- **WHEN** B completes first and its frame is acknowledged before A completes
- **THEN** the output placement, reported canvas, current token and receipt still match B
- **AND** A causes no extra mode revision or frame reissue

#### Scenario: A newer refresh observes the original mode
- **GIVEN** a confirmed output and an unfinished refresh A observing a different size
- **WHEN** a later refresh B observes the still-current mode and completes before A
- **THEN** A cannot resize the output or invalidate its existing token or confirmation

#### Scenario: Change density without changing logical size
- **GIVEN** a confirmed 2400 × 1800 output at scale 2
- **WHEN** the output changes to 1200 × 900 at scale 1 and later returns to its first mode
- **THEN** each transition issues a fresh token for a 1200 × 900 canvas with the same content revision
- **AND** echoing the original token cannot confirm either replacement frame

#### Scenario: Clear Preview while Live stays confirmed
- **GIVEN** separate Preview and Live assignments with confirmed content
- **WHEN** removing the selected queue entry clears Preview
- **THEN** Preview receives an explicit blank black frame and its previous token cannot confirm that frame
- **AND** Live retains its frame and receipt even if both roles have equal numeric revisions

### Requirement: Preserve local IPC results across overlapping requests
Authorized callers SHALL retain the existing command and event names, argument and result shapes, error and null semantics, and decimal revision precision. Each view SHALL apply only current results for each independently versioned collection or snapshot and release its subscriptions on teardown.

#### Scenario: An operator update overtakes a paged result
- **WHEN** a newer operator snapshot arrives before an older response containing the latest queue revision and Preview changes during paging
- **THEN** the operator keeps the newer snapshot and the complete current queue
- **AND** stale Preview pages are discarded and refreshed without repeating the originating mutation

#### Scenario: A listener finishes registering after teardown
- **WHEN** a view closes during event registration and is recreated
- **THEN** the late registration is released and only the active view handles subsequent updates
- **AND** a delayed older snapshot cannot undo a newer event, including revisions above the exact integer range of JavaScript numbers

### Requirement: Restore the committed Preview after a failed selection
If the latest Preview selection fails or its result cannot be fully loaded, the operator view SHALL reconcile with the current committed Preview before enabling actions that depend on it. Reconciliation SHALL preserve the selection error and SHALL NOT replay selections or mutations.

#### Scenario: A rejected choice overtakes a committed review selection
- **GIVEN** selection A of a held song part has committed and reached its Preview display while the operator still loads A's slides
- **WHEN** selection B supersedes that load and is rejected because it used the preceding review revision
- **THEN** the operator reports B's error and recovers A's selected part, complete slides, revision and review restrictions
- **AND** the operator and assigned Preview agree without changing Live, blackout or the queue

#### Scenario: A newer selection overtakes reconciliation
- **WHEN** selection C succeeds while the recovery read for B is pending and that read later succeeds or fails
- **THEN** C remains selected and no obsolete error, focus change or loading indicator replaces its result

#### Scenario: The recovery read fails
- **WHEN** the current committed Preview cannot be reloaded
- **THEN** actions using an unverified Preview remain unavailable and the operator can retry the read
- **AND** a successful retry restores the current Preview without repeating the failed selection or authorizing held parts
