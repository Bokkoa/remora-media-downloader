# Data Model: Media Inspection and Download

Entities from [spec.md](spec.md). Shapes are logical. Wire format is in [contracts/ipc.md](contracts/ipc.md).

## Where each entity lives

| Entity | Lifetime | Stored in |
|---|---|---|
| MediaLink, MediaPreview, MetadataSet, FormatCatalog | per inspection | memory (core) |
| DownloadJob | per download | memory (core); job folder on disk until finished |
| DownloadRecord | permanent | `records.json` |
| Settings | permanent | `settings.json` |

## MediaLink

- `raw`: text the user gave or the Remora link carried.
- `normalized`: the cleaned absolute link. Only `http` and `https` are accepted, maximum 2048 characters.
- `single_video_form`: the same link with playlist and tracking parts removed (FR-005).
- **Rules**: reject empty text, other schemes, local files, missing host, control characters. Error shown under the input (FR-003).

## MediaPreview

Result of inspecting a link.

- `kind`: `single` or `playlist`.
- `title`, `thumbnail_url` (optional), `duration_seconds` (optional), `uploader` (optional), `source_site`.
- `qualities`: ordered list of **QualityOption** (best first). Empty means nothing downloadable.
- `subtitle_languages`: list of language code plus display name.
- `metadata`: a **MetadataSet** with the original values.
- `playlist` (only for `kind = playlist`): `item_count`, `items` (title, index) as far as the flat listing gives them, and `single_video_available` (true when the link also names one video).
- **Rules**: unavailable media never yields a preview; it yields an error (FR-021).

### QualityOption

`id`, `label` (for example "1080p"), `approx_size_bytes` (optional), `is_best`.

### SubtitleLanguage

`code`, `name`, `is_auto_generated`.

## MetadataSet

Fixed list of fields, each with `original` and `value`:

`title`, `artist`, `album`, `album_artist`, `genre`, `year`, `comment`.

- **Rules**: at most 500 characters per value, no control characters, `year` is empty or four digits. Empty means "no value".
- A field is "changed" when `value` differs from `original`. Only changed fields are sent to the ffmpeg step.
- Unused for playlists (FR-018b).

## FormatCatalog (fixed data in core)

| Mode | Choices (v1) | Produced by |
|---|---|---|
| video | native container of the chosen quality | yt-dlp |
| audio | mp3, m4a, opus, flac, wav | yt-dlp's extraction (uses ffmpeg) |
| converted | wmv (video) | separate ffmpeg step |

A row has `id`, `mode`, `extension`, `needs_conversion_step`. Adding a format means adding a row.

## DownloadRequest

- `link`: normalized text; `single_video_only` (bool).
- `mode`: `video` or `audio`.
- `quality_id` (video) or `format_id` (audio or converted).
- `subtitle_languages`: list of codes (video only).
- `metadata_changes`: only changed fields (single item only).
- `destination`: the destination folder as stored in settings.
- **Rules**: `quality_id` must exist in the last preview; `format_id` must exist in the catalog; for a playlist, `metadata_changes` must be empty.

## DownloadJob (state machine)

```text
Starting -> Downloading -> Finishing -> Completed
                |              |      -> CompletedWithFailures   (playlist only)
                v              v
            Cancelling ---> Cancelled     (Downloading can also be marked stalled; see below)
Starting / Downloading / Finishing -> Failed
```

- **Fields**: `job_id`, `request`, `state`, `stalled` (true after 60 s without progress until progress resumes or the job ends), `item_index`, `item_count`, `item_title`, `percent` (optional, absent while Finishing), `speed`, `eta`, `completed_files` (final paths), `failed_items` (index, title, reason).
- **Invariants**:
  - At most one job is not in a final state (FR-015).
  - `Cancelled` and `Failed` jobs have deleted their job folder (FR-017).
  - Files in `completed_files` are kept, and each has a DownloadRecord.
  - An item is completed only once its file is in the destination and its record is saved. The start of the move is the commit point: before it a cancel discards the item; after it the item is kept whole. Never a file without a record, or a record without a file.
  - A final state is never left.

## DownloadRecord (persisted)

- `id`, `created_at`, `file_path` (absolute, final), `title`, `mode`, `format_id`, `site`.
- **Rules**:
  - Created only for a finished file.
  - A record points to exactly one file. Editing metadata creates a new file and a new record (FR-027).
  - `delete_file` deletes only `file_path` of that record, only if it is a regular file, only after the user chose "delete file" and confirmed the permanent-deletion warning. On failure the file and the record stay (FR-029).
  - Missing file on open or edit gives the "file not found" error (FR-028).

## Settings (persisted)

- `schema_version`
- `destination`: absolute folder, default the Windows Downloads folder; changed only by the user; remembered between sessions (FR-015a).
- `destination_usable` (computed, not stored): false when the folder is missing or not writable. Checked at startup and before each download.
- `last_subtitle_languages`: list of codes (optional).
- **Rules**: destination must exist, be a directory and be writable at the moment of saving and at each download start.

## Error kinds

See the layered enums in [plan.md](plan.md#error-handling-strategy) and the wire codes in [contracts/ipc.md](contracts/ipc.md#errors).
