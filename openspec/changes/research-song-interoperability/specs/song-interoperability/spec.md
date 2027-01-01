# Song interoperability evidence

## ADDED Requirements

### Requirement: Trace every format claim to evidence
The compatibility assessment SHALL distinguish observed source fields, project conventions and proposed mappings. It SHALL identify source versions or revisions and list unverified assumptions.

#### Scenario: An order field appears only in a local example
- **WHEN** a PsalmOpen example uses VerseOrder but the inspected external files lack it
- **THEN** the assessment labels the field a project convention pending confirmation
- **AND** the support claim remains limited to the inspected subset

### Requirement: Evaluate fidelity independently of structural validity
Each assessment SHALL cover section identity, ordering, line boundaries, attribution, source identity and known losses. It SHALL distinguish syntax, schema checks and semantic checks.

#### Scenario: A valid XML file contains a dangling reference
- **WHEN** a version-matched schema accepts an order containing an undefined section
- **THEN** the record reports structural acceptance and a semantic failure separately

#### Scenario: A performance skips a verse and repeats a refrain
- **WHEN** the definitions are v1, c, v2 and v3 and the performance is v1 c v2 c
- **THEN** the expected library contains all four definitions including v3
- **AND** the expected performance contains two references to the same c

### Requirement: Evaluate repeat imports and operator safety
The research record SHALL include expected results for unchanged content, source corrections, local conflicts, ambiguous identity and cancellation. Executed probes SHALL be distinguishable from future application acceptance cases.

#### Scenario: A correction reuses the same source identity
- **WHEN** the source changes the refrain and the song retains its identifier
- **THEN** the record distinguishes a correction from an unchanged duplicate
- **AND** it states how to protect local edits, queued copies and live output

### Requirement: Keep evidence reproducible and private
The assessment SHALL use redistributable synthetic fixtures for the repository and link to external reference sources.

#### Scenario: A community file is unavailable
- **WHEN** a historical sample is available but the community installation is unverified
- **THEN** the record identifies what was established and what remains a field check
- **AND** it contains no private export or third-party lyrics

### Requirement: Assess active revisions and capacity before enabling updates
The assessment SHALL define the identity of the displayed occurrence, distinguish direct Live from publication of a displayed Preview and bound expanded payloads before allocation.

#### Scenario: An accepted source revision reorders the active song
- **GIVEN** Preview and Live both refer to the imported song and the new revision changes the selected index's meaning
- **WHEN** the assessment compares publication from the old Preview with an explicit fresh selection
- **THEN** it requires publication of the displayed snapshot or a safe rejection if the snapshot expired
- **AND** fresh selection resolves the new revision even when the previous detached playback has the same song ID
- **AND** acceptance alone never changes the audience or queued material

#### Scenario: A title is copied into every occurrence
- **WHEN** a small lyric body and a large title would expand into many slides
- **THEN** the record includes title, metadata, repeated string and aggregate memory budgets
- **AND** it requires preflight before allocating slides for imported or legacy data

### Requirement: Distinguish variants and source revisions
The assessment SHALL state the policy for absent identifiers, language variants, multiple arrangements, credit loss, duplicate JSON members and independent personal copies.

#### Scenario: Multiple definitions share a name
- **WHEN** two variants or different section kinds match the same token
- **THEN** the record requires a unique resolution or explicit review before publication

#### Scenario: Two accepted versions converge
- **GIVEN** a future editor supports linked in-place edits with a baseline
- **WHEN** local and incoming content are identical and differ from the last accepted baseline
- **THEN** the assessment specifies advancement of the accepted baseline without rewriting the content
- **AND** current personal copies stay outside this linkage
