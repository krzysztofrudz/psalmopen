# Canonical song model delta

## ADDED Requirements

### Requirement: Select song Preview independently of display discovery
The operator SHALL be able to select a queued slide, stored song occurrence or eligible review part offline even when screen discovery fails or no output is assigned. Authorized Preview selections SHALL take precedence in IPC admission order, regardless of when work starts or finishes. Only the current request SHALL commit. Preview alone SHALL preserve Live, blackout, delivery, the queue and stored data.

#### Scenario: Inspect a held order without an output
- **GIVEN** screen discovery is unavailable and a held song has two safe parts
- **WHEN** the operator opens its review Preview and selects the second part
- **THEN** the second part is available locally without creating or assigning an output
- **AND** publication and enqueueing from that Preview remain blocked until explicit acceptance of its current revision

#### Scenario: The earlier request starts work last
- **GIVEN** a stored or review song request A is admitted before a valid Preview selection B
- **WHEN** B commits before A starts its asynchronous work
- **THEN** A returns no selection and cannot replace B, advance its revision or surface an obsolete error
- **AND** B retains its selected occurrence and any snapshot authorization

#### Scenario: A queue selection supersedes a pending song read
- **WHEN** a queued slide is selected while a stored or review song read is outstanding and the earlier read later succeeds or fails
- **THEN** the selected queue identity and Preview revision remain current
- **AND** the superseded request returns no selection and causes no stale error or publication

#### Scenario: Reject an invalid selection without a fallback
- **WHEN** the requested occurrence has an expired snapshot, a stale review revision or a missing queue ID
- **THEN** the selection fails and the last committed Preview and its revision remain unchanged
- **AND** no other occurrence is selected or authorized in its place

### Requirement: Save local recovery data without overwriting files
Original export and library backup SHALL publish a complete file only if the selected destination is vacant at publication. Backup SHALL fail if a SQLite sidecar is detected or its absence cannot be verified. Neither writing nor cleanup SHALL modify or remove a competing file. Cancellation SHALL return false, successful publication SHALL return true, and failure to guarantee exclusive publication SHALL report an error. Cleanup SHALL target only work files owned by the operation.

#### Scenario: Cancel or choose an existing destination
- **WHEN** the operator cancels either save operation
- **THEN** no output is created and the library is unchanged
- **AND** choosing an existing file on retry fails without changing its contents

#### Scenario: A vacant backup name has a conflicting SQLite sidecar
- **GIVEN** `backup.sqlite` is absent but `backup.sqlite-wal`, `backup.sqlite-shm` or `backup.sqlite-journal` exists at the initial or final destination check
- **WHEN** the operator attempts to save the library backup as `backup.sqlite`
- **THEN** the operation reports an error and no database is published at that path
- **AND** all existing sidecars retain their names and bytes, and the source library remains unchanged

#### Scenario: The destination is replaced during backup
- **GIVEN** a backup is in progress and another writer puts a file at the selected path and replaces it with a different file
- **WHEN** the backup reaches publication or fails during a later step
- **THEN** the operation reports failure and the replacement remains present with its original bytes
- **AND** cleanup leaves the replacement and the source database untouched

#### Scenario: Fail before publication
- **GIVEN** the selected path is vacant and owned work files can be removed
- **WHEN** writing or flushing an original fails or a backup cannot finish
- **THEN** the operation reports failure, removes its work files and leaves the destination vacant and the source intact
- **AND** the operator can explicitly retry with a new destination

#### Scenario: Exclusive publication is unavailable
- **WHEN** the destination filesystem cannot safely publish a new file without replacement
- **THEN** the save fails without exposing a partial result or overwriting another file

### Requirement: Preserve original bytes and database consistency in recovery copies
The application SHALL export retained originals without display transformations and back up a consistent local database preserving its schema version, rows and existing search index state, including an absent index. Readable recovery SHALL permit these operations without rebuilding the index, retrying migration or enabling writes to the source.

#### Scenario: Export a retained original
- **WHEN** the operator exports an `order_review` song after inspecting or accepting its available parts
- **THEN** the exported bytes match the retained source fragment including sequence and formatting markers
- **AND** export of a ready song as a review original is rejected

#### Scenario: Recover legacy data after interrupted migration
- **GIVEN** the previous database is readable in recovery and has a working full-text index
- **WHEN** the operator exports a legacy row and creates a backup
- **THEN** the legacy export preserves field types and original bytes in the existing hexadecimal JSON format
- **AND** the backup reopens at the source schema version with matching rows and indexed search results while the source stays in recovery

#### Scenario: Back up a readable library without a full-text index
- **GIVEN** a recovery database without a full-text index contains song number 9 titled "Łaska i żółć"
- **WHEN** the operator backs it up and the copy is opened for read-only recovery
- **THEN** the copy retains the source schema version and rows with the index still absent
- **AND** fallback searches for "laska", "zolc" and "9" find the same song in both databases without repairing either

#### Scenario: No readable recovery database
- **WHEN** an export or backup is requested with a new destination and the recovery database cannot be read
- **THEN** the operation fails without creating an output file or modifying the source
