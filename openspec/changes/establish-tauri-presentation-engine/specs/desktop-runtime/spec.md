# Desktop Runtime Delta

## MODIFIED Requirements

### Requirement: Launch a standalone desktop application
The packaged application SHALL start offline with one interactive operator window using local assets and the system WebView. A separate virtual audience window SHALL open only on explicit operator action.

#### Scenario: Start and restart offline
- **GIVEN** the system runtime prerequisites are installed but no network or developer tools are available
- **WHEN** the user launches the application
- **THEN** one operator window provides an application information button and separate command and event indicators
- **AND** closing the operator window exits the application, including any open audience window, and relaunching restores the same functionality

### Requirement: Restrict native access
The application SHALL grant access only to trusted local windows. The operator window controls presentation and retains application diagnostics; the virtual audience window can only read output state, subscribe to updates, and signal readiness. Remote application content and unrestricted navigation SHALL be blocked.

#### Scenario: Reject unauthorized access
- **WHEN** a remote origin or an unauthorized window attempts to invoke an application command or subscribe to its events
- **THEN** access is denied

#### Scenario: Restrict the virtual audience window
- **WHEN** the trusted local audience window requests output state or signals readiness
- **THEN** the relevant operation is permitted
- **AND** attempts to read operator-only state, change the presentation, open windows, or emit application events are denied

#### Scenario: Enforce the production security policy
- **WHEN** a desktop window attempts to load a remote script, navigate externally, execute a shell command or access arbitrary files
- **THEN** the attempted operation is blocked
