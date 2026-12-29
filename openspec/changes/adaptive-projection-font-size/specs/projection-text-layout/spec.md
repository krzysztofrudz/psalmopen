# Projection Text Layout

## Purpose

Fit the full text of each prepared slide to its audience display and show the same layout in the operator workspace before publishing.

## ADDED Requirements

### Requirement: Use the target canvas
Each physical route SHALL lay out text using its own positive logical display dimensions. Virtual output and reference previews SHALL use 1920 × 1080. The centered text field SHALL use 90% of the width and all of the height, with a line-height multiplier of 1.25.

#### Scenario: Physical and virtual outputs use different aspect ratios
- **GIVEN** a 1200 × 900 physical target and an active virtual output
- **WHEN** a slide is displayed
- **THEN** the physical text field is 1080 × 900 and the virtual field is 1728 × 1080
- **AND** resizing the virtual window only scales and centers its fixed canvas

### Requirement: Fit the complete slide at the largest allowed size
The standard SHALL be 92 px at 1920 × 1080 and proportional to the limiting canvas dimension. Preserve it exactly if at most 11 visual lines fit. Otherwise choose the largest fitting 0.25 px step from 1 px inclusive and strictly below standard. If none fits, lay out the text at the smaller of 1 px and standard and scale it uniformly into the text field. Each candidate SHALL be rewrapped.

#### Scenario: Eleven lines on different targets
- **WHEN** 11 short lines are shown on 1920 × 1080 and 1200 × 900
- **THEN** the first target uses 78.5 px because standard overflows and the second uses its standard of 57.5 px

#### Scenario: More than eleven lines already fit at standard
- **WHEN** 12 short lines are shown on 1200 × 900
- **THEN** they are all displayed at 57.25 px, strictly below standard

#### Scenario: Source lines wrap
- **WHEN** ten source lines wrap to twelve at standard
- **THEN** a smaller size is used even if it wraps to eleven or fewer lines

### Requirement: Preserve slide text and slide boundaries
Rendering SHALL preserve authored text, spaces, and interior blank lines. CRLF, CR and LF SHALL mark single breaks; a final break ends the preceding line without adding another. Wrapping SHALL not insert hyphens or split graphemes. The renderer SHALL not clip, scroll, truncate, modify or split the slide.

#### Scenario: Dense and unbroken text
- **WHEN** a slide contains text wider than the field without spaces, or more rows than fit at 1 px
- **THEN** text wraps or scales until the entire slide fits
- **AND** the next navigation action advances by one authored slide

#### Scenario: Draft or library part exceeds the former limits
- **WHEN** a single draft section or stored song part exceeds 16 source lines or 360 characters
- **THEN** preview, direct playback and queueing keep it as one slide
- **AND** stored part boundaries, explicit `---` separators and requested blank-line splits still define separate slides

#### Scenario: Empty slide
- **WHEN** a dense slide is followed by an empty slide
- **THEN** no previous text is visible and the next nonempty slide starts its calculation from standard

### Requirement: Preview the selected output faithfully
For the same slide and target, operator and output canvases SHALL produce identical logical font size, line-height, wrapping, position and margins. The operator canvas SHALL apply only uniform scaling and letterboxing. With multiple relevant outputs, the operator SHALL be able to select the target being inspected independently of routing and live controls.

#### Scenario: Select a preview target without publishing
- **GIVEN** two physical live routes with different aspect ratios and an active virtual output
- **WHEN** the operator changes the Preview slide, target and workspace zoom
- **THEN** the Preview layout matches the chosen target for that slide and live output stays unchanged
- **AND** after explicit publication the corresponding Live monitor and audience layout match

### Requirement: Reflow when slide or logical geometry changes
Each canvas SHALL recalculate from standard when its slide, text, logical dimensions or available font metrics change. Intermediate sizes and stale results SHALL never be displayed. Blackout SHALL clear the appropriate output immediately; restoring it SHALL show the current fitted slide. The existing physical disconnect and explicit reassignment rules SHALL apply.

#### Scenario: Rapid navigation and physical geometry change
- **WHEN** the operator changes from short to long and back, or an assigned physical display changes resolution at the same position
- **THEN** the rendered layout reflects the newest slide and dimensions
- **AND** after disconnect and explicit reassignment the layout uses the reconnected target's dimensions
