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
The project SHALL automate compilation for Linux x86-64 in GitLab. The pipeline SHALL support additional native compilation jobs on registered macOS Apple Silicon, macOS Intel and Windows x86-64 runners, with separate results per target.

#### Scenario: Run continuous integration
- **WHEN** the GitLab pipeline runs for `develop` or a merge request targeting it
- **THEN** it checks formatting, lint, frontend diagnostics, Rust and frontend tests, contract synchronization, OpenSpec and the Linux desktop build
- **AND** any failed check or enabled target fails the pipeline and identifies the failing step

#### Scenario: Compile on additional native targets
- **GIVEN** project runners are registered for the three additional native targets
- **WHEN** the native CI matrix is enabled
- **THEN** GitLab verifies the Rust host and compiles the desktop application on each matching native runner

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
