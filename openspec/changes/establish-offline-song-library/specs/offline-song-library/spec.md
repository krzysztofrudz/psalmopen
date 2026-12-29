# Offline Song Library

## Purpose

Let the operator prepare a presentation from local songs without depending on an internet connection or affecting live output during preparation.

## ADDED Requirements

### Requirement: Save manually entered lyrics locally
The operator SHALL be able to save a titled text as a local song, with blank lines separating song parts.

#### Scenario: Write and queue a song
- **WHEN** the operator saves manually entered lyrics
- **THEN** the song remains in the library after restart
- **AND** the operator can queue its parts without publishing them

### Requirement: Import a plain-text songbook locally
The operator SHALL be able to import a local plain-text VideoPsalm songbook, view the result, and retain successfully imported songs after application restart.

#### Scenario: Import and then reopen
- **WHEN** the operator imports a supported songbook and restarts the application
- **THEN** its valid songs are searchable offline
- **AND** importing the same records again does not create duplicates or overwrite existing songs

#### Scenario: Report an unsupported or damaged import
- **WHEN** the operator imports an unreadable or unsupported file
- **THEN** the application reports the failure and leaves existing songs unchanged

### Requirement: Find songs offline
The library SHALL allow the operator to search by title, lyrics, or song number without a network connection.

#### Scenario: Search without Polish diacritics
- **WHEN** the operator searches for a word without Polish diacritics
- **THEN** matching songs with diacritics can be found
- **AND** results identify the song and its songbook

### Requirement: Add a song without publishing it
The application SHALL append the parts of a song result to the active presentation queue without changing the current preview or the slide on air.

#### Scenario: Queue several songs without replacing earlier slides
- **WHEN** the operator queues several song results in succession
- **THEN** each song's slides appear after the existing slides in the order added
- **AND** the current preview and audience frame remain unchanged

#### Scenario: Prepare a song while another slide is on air
- **WHEN** the operator adds a song to the queue and previews one of its slides
- **THEN** the audience continues to see the previous live state
- **AND** publishing the preview or explicitly navigating the live queue can show the new slides

### Requirement: Rehearse the workflow without an external songbook
The application SHALL let the operator load a bundled original sample songbook on demand.

#### Scenario: Rehearse with sample songs
- **WHEN** the operator loads the included sample
- **THEN** its songs can be searched and queued through the same controls as imported songs
