# desktop-runtime Specification

## Purpose

Let users run PsalmOpen offline and verify local communication with the native application on supported desktops.

## Requirements

### Requirement: Launch a standalone desktop application
The packaged application SHALL open one interactive main window offline using local assets and the system WebView, without accounts, development tools or external services.

#### Scenario: Start and restart offline
- **GIVEN** the system runtime prerequisites are installed but no network or developer tools are available
- **WHEN** the user launches the application
- **THEN** one window provides an application information button and separate command and event indicators
- **AND** closing the window exits the application and relaunching restores the same functionality

### Requirement: Retrieve application information
The frontend SHALL request application information through the typed local command `get_app_info` and display its result.

#### Scenario: Request information offline
- **WHEN** the user presses the information button without network connectivity
- **THEN** the backend returns nonempty strings for `name`, `version`, `platform` and `architecture`
- **AND** the interface displays all four values and command success

#### Scenario: Recover from a failed invocation
- **WHEN** the command fails
- **THEN** the user sees a readable error and can retry without restarting
- **AND** a successful retry replaces the error with the result

### Requirement: Confirm backend event delivery
The backend SHALL emit `app-info-requested` for each successful information request. The interface SHALL indicate actual event receipt independently of command completion.

#### Scenario: Either delivery order
- **GIVEN** the interface has subscribed before enabling requests
- **WHEN** the event arrives before or after the response
- **THEN** both indicators reflect their respective outcomes regardless of order
- **AND** the response alone never signals event receipt

#### Scenario: Recover from subscription failure
- **WHEN** listener registration fails
- **THEN** the interface reports the failure and offers a retry without creating duplicate subscriptions

#### Scenario: Reopen the interface
- **WHEN** the interface is destroyed and recreated
- **THEN** the old subscription is released and only the active interface processes new events

### Requirement: Restrict native access
The application SHALL restrict native commands and event access to the trusted local main window and block remote application content and unrestricted navigation.

#### Scenario: Reject unauthorized access
- **WHEN** a remote origin or an unauthorized window attempts to invoke the command or subscribe to its event
- **THEN** access is denied

#### Scenario: Enforce the production security policy
- **WHEN** the main window attempts to load a remote script, navigate externally, execute a shell command or access arbitrary files
- **THEN** the attempted operation is blocked

### Requirement: Generate frontend IPC contracts from Rust
The project SHALL generate version-controlled TypeScript definitions for IPC DTOs from Rust and verify the complete generated file set without modifying the checkout.

#### Scenario: Generate IPC bindings
- **WHEN** a developer runs `pnpm bindings:generate`
- **THEN** `src/types/generated/` contains only current IPC definitions matching serialized payloads, including structured event payloads if present
- **AND** repeated generation from unchanged inputs produces identical files

#### Scenario: Detect contract drift
- **GIVEN** a generated file is outdated, missing, unexpected or obsolete
- **WHEN** `pnpm bindings:check` runs locally or in CI
- **THEN** it fails, identifies the affected paths and suggests the regeneration command
- **AND** it leaves the checkout unchanged

#### Scenario: Verify synchronized bindings
- **WHEN** the file set and contents match fresh generation
- **THEN** `pnpm bindings:check` succeeds without changing the checkout

### Requirement: Reproduce the development environment
The project SHALL declare exact Rust, Node.js and pnpm versions and version both dependency lockfiles.

#### Scenario: Prepare a clean checkout
- **GIVEN** documented platform prerequisites
- **WHEN** a contributor follows the setup instructions from a clean checkout
- **THEN** the declared tools resolve dependencies from the lockfiles without updating them
- **AND** `pnpm dev` launches the desktop application

### Requirement: Verify supported desktop builds
The project SHALL automate compilation and packaging for macOS Apple Silicon, macOS Intel, Windows x86-64 and Linux x86-64 and report verification results separately by target.

#### Scenario: Run continuous integration
- **WHEN** a commit is pushed to `develop` or `main`, or a pull request targets either branch
- **THEN** it checks formatting, lint, frontend diagnostics, Rust and frontend tests, contract synchronization, OpenSpec and all four desktop builds
- **AND** each successful build uploads its installable package as a separate job artifact
- **AND** any failed check or target fails the workflow and identifies the failing step

#### Scenario: Report verification coverage
- **WHEN** a target compiles but has no package or runtime test
- **THEN** its report distinguishes configuration, compilation, packaging, startup, functional checks and physical hardware checks, marking unperformed checks as unverified

### Requirement: Keep the active desktop tree self-contained
The active development branch SHALL contain only the Tauri application and its development tooling. The historical Electron application SHALL be independently available on `legacy/electron`.

#### Scenario: Verify and build a fresh Tauri checkout
- **GIVEN** a fresh checkout of `develop`
- **WHEN** a contributor runs `pnpm verify` and `pnpm build` with the documented prerequisites
- **THEN** both succeed using the Tauri tree and its locked dependencies
- **AND** neither the checkout nor the package contains legacy application or experiment sources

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
