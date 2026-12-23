# Feature Specification: Media Inspection and Download

**Feature Branch**: `main` (no feature branch; project workflow commits to main)

**Created**: 2026-12-22

**Status**: Draft

**Input**: User description: "@docs/drafts/media-inspection.md"

## Clarifications

### Session 2026-12-22

- Q: Can the user choose video quality, or does Remora always pick the best? → A: User picks from the available qualities; the best is preselected.
- Q: If one video in a playlist is unavailable or fails, stop or continue? → A: Skip it, continue, and show a summary of failures at the end.
- Q: In a playlist, are choices per item or for the whole playlist? → A: One set of choices (mode, quality or format, subtitle languages) for the whole playlist; no per-item metadata editing.
- Q: Can earlier downloads be removed from the list, and does that delete the file? → A: Yes, removable; the user is asked whether to delete the file too.
- Q: What happens if the user closes Remora during a download? → A: Remora asks for confirmation; confirming cancels the download. All temporary and partial files of a cancelled or failed download are removed (replaces earlier "mark partial files as incomplete").

### Session 2026-12-23

- Q: Does "delete file" use the Recycle Bin or delete permanently? → A: Permanent deletion, with a clear warning that it cannot be undone. (Changed on 2026-12-23: the Recycle Bin was first chosen, then dropped because it needs an extra dependency.)
- Q: What accessibility level must Remora meet? → A: Keyboard-only use, visible focus, 4.5:1 text contrast, and solid or non-animated fallbacks when Windows transparency or animation is off. Screen-reader support is not required in this release.
- Q: What happens to an item being finalized (tags, conversion, move) when the user cancels? → A: Anything not yet in the destination is discarded; an item that already arrived stays as a finished download.
- Q: How is the save folder chosen, and does it persist? → A: Windows Downloads folder by default; the user can change it in the app and the choice is remembered.
- Q: How long to wait on a stalled lookup or download? → A: Lookup ends after 30 seconds with the connection error and "try again". After 60 seconds without download progress, Remora asks "keep waiting or stop?".

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Paste a link and preview the media (Priority: P1)

The user pastes a media link, either manually or with a paste button, and Remora validates it and shows a preview of the media (title, thumbnail, duration, channel and similar details). Nothing is saved to disk at this point.

**Why this priority**: Every other capability starts here. Alone it already delivers value: the user confirms the link is the right media before committing to a download.

**Independent Test**: Paste a valid YouTube link, then an invalid text. The first shows a preview and the second shows an error under the input. Check the download folder: no files were created.

**Acceptance Scenarios**:

1. **Given** the app is open, **When** the user pastes a valid link, **Then** a preview of the media is shown and a download action becomes available.
2. **Given** the app is open, **When** the user clicks the paste button and the clipboard holds a link, **Then** the link fills the input and is inspected as in scenario 1.
3. **Given** the user enters an invalid or unsupported link, **When** validation runs, **Then** an error message appears directly under the input field and no preview is shown.
4. **Given** a preview is shown, **When** the user closes the app without pressing download, **Then** no file was written to disk.

---

### User Story 2 - Download a video with embedded information (Priority: P2)

From a previewed link, the user picks a quality from those available (the best is preselected) and downloads the video. The saved file carries its own information: title and other descriptive metadata, the thumbnail, and subtitles in the languages the user chose.

**Why this priority**: This is the core purpose of the app.

**Independent Test**: Download a video that has subtitles. Open the file in a media player: title, cover image and chosen subtitle languages are present.

**Acceptance Scenarios**:

1. **Given** a previewed video, **When** the user opens the quality choice, **Then** only qualities available for that media are listed, and the best one is preselected.
2. **Given** a previewed video, **When** the user presses download, **Then** progress is shown and the finished file contains metadata, thumbnail and the selected subtitle languages.
3. **Given** a download is in progress, **When** the user cancels, **Then** the download stops and an info message says it was cancelled by the user.
4. **Given** a file with the same name already exists in the destination, **When** the download finishes, **Then** the existing file is untouched and the new file gets a different name.
5. **Given** a download is cancelled or fails, **When** the user looks at the destination and at Remora's temporary storage, **Then** no partial or temporary file from that download remains, and no entry for it appears in the list of earlier downloads.
6. **Given** a download is running, **When** the user tries to close Remora, **Then** a confirmation is shown; if the user declines, the download continues, and if the user confirms, Remora cancels the download, removes its temporary and partial files, and closes.

---

### User Story 3 - Download audio only (Priority: P3)

The user chooses audio-only and picks an output audio format. The file embeds the thumbnail as cover art, and artist and title information taken from the media's name when it follows an "Artist - Title" pattern.

**Why this priority**: Common use case, but it builds on the video flow.

**Independent Test**: Download a music link as audio. The file shows cover art, artist and title in a music player.

**Acceptance Scenarios**:

1. **Given** a previewed link, **When** the user selects audio-only and a format, **Then** the saved file is audio in that format with cover art and title/artist.
2. **Given** the user selects a format that the download tool cannot produce by itself (for example FLAC or WMV), **When** the download finishes, **Then** the file is delivered in that format through conversion, with metadata kept.

---

### User Story 4 - Edit metadata (Priority: P4)

An extra settings button lets the user see the metadata available for the media and replace values with their own (for example title, artist, album) for the video or audio file. This works before a download, and also for files Remora downloaded earlier.

**Why this priority**: Valuable polish; the app works without it.

**Independent Test**: Before downloading, change the title and artist. Download. The saved file shows the user's values, not the originals.

**Acceptance Scenarios**:

1. **Given** a previewed media, **When** the user opens the metadata settings, **Then** the available metadata is listed and editable.
2. **Given** the user changed values, **When** the download completes, **Then** the file carries the user's values.
3. **Given** the file was produced through conversion, **When** the user edited metadata, **Then** the edits are applied there as well.
4. **Given** a file Remora downloaded earlier, **When** the user opens its metadata settings and saves changes, **Then** the result is saved as a new file with the user's values, and the earlier file is untouched.
5. **Given** an earlier download whose file was moved or deleted, **When** the user tries to edit it, **Then** the user is told the file was not found.
6. **Given** the list of earlier downloads, **When** the user removes an entry, **Then** the user is asked whether to also delete the file; "keep file" is preselected; choosing "keep file" removes only the entry, and choosing "delete file" shows a warning that the deletion is permanent and cannot be undone, and on confirmation removes the entry and deletes the file.
7. **Given** the removal question is shown, **When** the user dismisses it without choosing, **Then** nothing is removed or deleted.
8. **Given** the user confirmed "delete file" and the file cannot be deleted (for example it is open in another program or access is denied), **When** the removal runs, **Then** the file and the entry are kept and the user is told why.

---

### User Story 5 - Download a playlist safely (Priority: P5)

When the link is part of, or points to, a playlist, Remora warns that several videos would be downloaded and asks for confirmation. The user can confirm the whole playlist, or download only the single video from the link.

**Why this priority**: Prevents accidental bulk downloads; depends on the single-download flow.

**Independent Test**: Paste a link that belongs to a playlist. A confirmation appears with both options. Choosing single video downloads exactly one file.

**Acceptance Scenarios**:

1. **Given** a link pointing to a playlist, **When** inspection finishes, **Then** a warning states that multiple videos will be downloaded and asks for confirmation before anything starts.
2. **Given** the warning is shown, **When** the user chooses "only this video", **Then** only the video from the link is downloaded.
3. **Given** a playlist download is running, **When** the user cancels, **Then** it stops, the info message about cancellation is shown, and remaining items are not downloaded.
4. **Given** a playlist download where an item is unavailable or fails, **When** the sequence reaches it, **Then** that item is skipped, the rest continue, and when the sequence ends a summary lists each failed item with its reason.
5. **Given** a confirmed playlist, **When** the user sets mode, quality or format and subtitle languages, **Then** the same choices apply to every item, and metadata editing is not offered for the playlist.
6. **Given** a link carrying both a video and a playlist reference, **When** the user chooses single video, **Then** the playlist part is ignored.

---

### User Story 6 - Open a download from the browser (Priority: P6)

From the media's own site, the user can follow a Remora link that opens the app with that media link already inspected, without copying and pasting.

**Why this priority**: Convenience only; the paste flow covers the need.

**Independent Test**: Open a Remora link containing a media link from a browser. Remora opens (or comes to front) with that media link inspected.

**Acceptance Scenarios**:

1. **Given** Remora is closed, **When** the user follows a Remora link containing a valid media link, **Then** Remora starts and shows the preview for that media link. No download starts by itself.
2. **Given** Remora is already open, **When** the user follows a Remora link, **Then** the existing window comes to front and shows the preview.
3. **Given** a Remora link contains an invalid, unsupported or malformed media link, **When** it is followed, **Then** the invalid-link error is shown, exactly as for a pasted link.
4. **Given** a Remora link is followed while a download is running, **When** the app opens it, **Then** the running download is not interrupted.

---

### Edge Cases

- A private or deleted video: a toast says the video was unavailable.
- The internet connection is lost while inspecting: the preview area shows a network error with a try again button. Expandable details with a copy button are available.
- A download stalls (no progress for 60 seconds): the user is asked to keep waiting or stop; the question does not block cancelling or closing the window.
- The connection is lost mid-download: the download fails with a network error, its temporary and partial files are removed, and the user can retry.
- The clipboard is empty or holds non-link text when the paste button is used: the input shows the same invalid-link error.
- The user follows a Remora link with unexpected content, such as a very long or odd text: handled as an invalid link.
- The user cancels at the instant a file is being moved to the destination: either the complete file and its record exist, or neither exists. Never a partial file.
- The user starts a second download while one is running: not allowed (see requirements).
- The user pastes a new link while a preview or download exists: the previous preview is replaced, and a running download is not interrupted.
- The destination folder is missing or not writable, including a remembered folder that no longer exists: the user sees a clear error before the download starts and is asked to choose another folder.
- A subtitle language requested is not available for the media: the download continues without it and the user is told.
- The media link is a live stream or has no downloadable formats: shown as unavailable, with the reason.

## Requirements *(mandatory)*

### Functional Requirements

**Link input**

- **FR-001**: System MUST accept the wide range of link formats used by common video sites, with YouTube links the primary target.
- **FR-002**: Users MUST be able to fill the link input by pasting manually or by pressing a paste button.
- **FR-003**: System MUST show an invalid-link error directly under the input field.
- **FR-004**: System MUST NOT save any file until the user presses download.
- **FR-005**: System MUST remove tracking and playlist details from a link when the user chooses to download only the single video.

**Preview**

- **FR-006**: System MUST show a preview of the inspected media before download.

**Formats and metadata**

- **FR-007**: System MUST embed available metadata, the thumbnail, and subtitles in user-selected languages into downloaded video files.
- **FR-007a**: System MUST let the user choose a video quality from those available for the media, with the best one preselected.
- **FR-008**: Users MUST be able to choose audio-only output and an audio format.
- **FR-009**: For audio-only files, System MUST embed the thumbnail as cover art, and set artist and title from an "Artist - Title" pattern in the media title when present.
- **FR-010**: System MUST support output formats beyond those the download tool produces natively (for example FLAC and WMV) through conversion.
- **FR-011**: Users MUST be able to view and edit the available metadata for a media item before it is downloaded.
- **FR-012**: Metadata edits MUST apply to converted files as well.

**Download control**

- **FR-013**: System MUST show progress for running downloads.
- **FR-014**: Users MUST be able to cancel a download at any moment, and System MUST show an info message that it was cancelled by the user.
- **FR-014a**: A lookup that takes longer than 30 seconds MUST end with the connection error and a try again button (FR-022). When a download shows no progress for 60 seconds, System MUST ask the user whether to keep waiting or stop. Stopping ends the download as failed, with the cleanup of FR-017. Keeping on waiting asks again after another 60 seconds without progress.
- **FR-015**: System MUST allow only one active download at a time. While one runs, new downloads cannot start.
- **FR-015a**: System MUST save files to the Windows Downloads folder by default, let the user change the destination folder in the app, and remember the choice between sessions. The current destination MUST be visible before a download starts.
- **FR-016**: System MUST never overwrite an existing file; the new file gets a distinct name.
- **FR-017**: When a download is cancelled or fails, System MUST remove every temporary and partial file that download created. Files of items already completed (for example earlier items in a playlist) are kept. An item counts as completed only once its file is in the destination; a cancel during that item's finishing steps (tag rewrite, conversion, move) discards it, and a cancel after it arrived keeps it with its record.
- **FR-017a**: When the user tries to close Remora during a download, System MUST ask for confirmation. Confirming cancels the download and applies FR-017; declining keeps it running.

**Playlists**

- **FR-018**: System MUST support downloading a playlist as a sequence of videos, one after the other, and the sequence MUST be cancellable.
- **FR-018a**: In a playlist, a failed or unavailable item MUST NOT stop the sequence; System MUST show at the end which items failed and why.
- **FR-018b**: A playlist download MUST use one set of choices (video or audio, quality or format, subtitle languages) for all items. Per-item metadata editing is not available for playlists; metadata is embedded as found.
- **FR-019**: Before a playlist download starts, System MUST warn the user that multiple videos will be downloaded and require confirmation.
- **FR-020**: At that warning, the user MUST be able to choose to download only the single video from the link.

**Errors**

- **FR-021**: For a private or deleted video, System MUST show a toast saying the video was unavailable.
- **FR-022**: On network loss, System MUST show a connection error in the preview area with a try again button.
- **FR-023**: Every error MUST offer expandable technical details with a copy button, and details MUST NOT expose secrets or cookies.

**Browser hand-off**

- **FR-024**: System MUST register a Remora link type, so that following such a link in a browser opens Remora with the contained media link inspected.
- **FR-025**: A Remora link MUST be treated as untrusted input: it is validated like a pasted link, and it MUST NOT start a download without the user's action.

**Metadata of earlier downloads**

- **FR-026**: System MUST keep a record of files it downloaded, so the user can pick one and edit its metadata.
- **FR-027**: Editing metadata of an earlier download MUST produce a new file and leave the earlier file untouched.
- **FR-029**: Users MUST be able to remove an entry from the list of earlier downloads. System MUST ask whether to also delete the file, with "keep file" preselected. Choosing "delete file" MUST show a warning that the deletion is permanent and cannot be undone, and MUST require a second confirmation. System MUST delete only the file recorded for that entry. If the file cannot be deleted, the file and the entry are kept and the user is told why.
- **FR-028**: System MUST tell the user when a recorded file no longer exists.

**Accessibility**

- **FR-030**: Every action in this feature MUST be possible with the keyboard alone, in a logical focus order.
- **FR-031**: The element with focus MUST always be visibly marked.
- **FR-032**: Text and essential icons MUST have a contrast ratio of at least 4.5:1 against their background, including on translucent or blurred surfaces.
- **FR-033**: When Windows transparency effects or animations are turned off, System MUST show solid surfaces and no non-essential motion. Information MUST NOT depend on colour alone.

### Key Entities

- **Media link**: what the user enters; valid or invalid; may refer to one video or a playlist.
- **Media preview**: title, thumbnail, duration, source, available qualities, available subtitle languages and available metadata, for one media item.
- **Metadata set**: descriptive values of a media item (title, artist, and others); original values plus the user's replacements.
- **Download record**: a finished download kept for later: where the file is, when it was made, and its metadata.
- **Download job**: one requested download with chosen options (video or audio, format, subtitle languages, metadata values), state (running, finished, cancelled, failed) and progress.
- **Playlist**: ordered list of media items downloaded one at a time as one cancellable sequence.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: A user sees a preview within 5 seconds of pasting a valid link on a typical home connection.
- **SC-002**: An invalid link shows its error under the input within 1 second.
- **SC-003**: 100% of finished downloads contain the title, thumbnail and selected subtitle languages when those exist for the media.
- **SC-004**: Cancelling stops the download and shows the message within 2 seconds.
- **SC-005**: No file exists in the destination after a preview-only session, and no existing file is ever overwritten across all tests.
- **SC-006**: A playlist download never starts without the user's confirmation.
- **SC-007**: A first-time user completes "paste link, download video" without help in under 1 minute.
- **SC-008**: The app stays responsive (no freeze) during inspection and downloads.
- **SC-009**: After any cancelled or failed download, 0 leftover temporary or partial files remain in the destination or in Remora's temporary storage.
- **SC-010**: A user can complete "paste link, download video" using only the keyboard, and every text and essential icon meets a 4.5:1 contrast ratio in both Windows light and dark modes.

## Assumptions

- Windows is the only platform.
- Screen-reader support (announcements, labelled landmarks) is outside this release. Accessibility is limited to FR-030 to FR-033.
- Users are the author and a few friends; there is no account or sign-in.
- Subtitle language selection is made by the user from the languages available for the media.
- The chosen destination applies to new downloads only; earlier files are never moved.
- "Playlist" includes any link the download tool treats as a multi-video sequence.
- Download and conversion tools ship with the app (project decision).
- Cookies, logins and age-restricted content are out of scope for this feature.
- The source link is not recorded in file metadata unless the user adds it.
- Editing an earlier download means producing a new file, because files are never overwritten.
- Only files Remora downloaded can be edited; arbitrary files on disk are out of scope.
- A second download is blocked (button disabled, with a short explanation) rather than queued.
