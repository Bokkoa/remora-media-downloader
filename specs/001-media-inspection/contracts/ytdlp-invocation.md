# Contract: how Remora runs yt-dlp and ffmpeg

The only place that knows yt-dlp's options is `src-tauri/src/adapters/ytdlp/`. This file is the allow-list the constitution asks for. Rust builds every argument from fixed choices. No user text is ever placed inside an option's value except where noted, and then as its own argument, never joined into a template.

All flags were checked to exist in yt-dlp 2026.10.26 (`--help`). Their exact behaviour is **VERIFY** in the manual smoke run.

## Always present

| Option | Purpose |
|---|---|
| `--ignore-config` | A user's own yt-dlp config file cannot change behaviour |
| `--no-update` | The bundled version is the tested one |
| `--no-exec` | Never run external commands |
| `--no-playlist` or `--yes-playlist` | Always explicit; never left to the default |
| `--ffmpeg-location <bundled folder>` | The bundled ffmpeg, absolute path |
| `--color no_color` and `--newline` | Output parsable line by line |
| `--socket-timeout 20` | A stalled connection ends in an error |

## Inspect run

`--dump-single-json --flat-playlist --no-warnings --skip-download` plus the link. Time limit 30 s, enforced by Remora.

## Download run

| Option | Value | Notes |
|---|---|---|
| `--paths home:<job folder>` and `--paths temp:<job folder>` | job folder under app data | R4 |
| `--output` | `%(title).150B [%(id)s].%(ext)s` | fixed |
| `--windows-filenames`, `--no-mtime` | none | safe names |
| `--progress-template` | tagged template | R6 |
| `--print` | tagged `after_move` line with the final file path | R6 |
| `--embed-metadata`, `--embed-thumbnail` | none | FR-007, FR-009 |
| `--embed-subs`, `--sub-langs <codes>` | codes validated against the preview | video only; each code matches `[A-Za-z0-9-]{1,16}` |
| `-f <selector>` | built from `qualityId`, which Rust itself produced | video only |
| `-x --audio-format <id>` | `id` from the format catalog | audio only |
| `--parse-metadata "title:%(artist)s - %(title)s"` | fixed text | FR-009: "Artist - Title" split for audio |

## Not allowed (each addition needs a risk review, constitution §3)

Nothing from the UI can add an option. Candidates for later allow-listed options each need a written risk review: output folder (never: Remora controls it), cookies and login, `--exec`, `--proxy`, config files, plugins, any option taking a path or a template.

## ffmpeg runs

| Purpose | Shape |
|---|---|
| Rewrite tags | `-i <in> -map 0 -c copy -metadata key=value ... <out>`. Each `key=value` is a separate argument from the fixed field list. |
| Read tags | `-i <file> -f ffmetadata -` |
| Convert (WMV) | `-i <in> <fixed codec options for the catalog row> <out>` |

Input and output paths are inside the job folder or the record's own file. They are checked after resolving the real path.

## Exit and error mapping (adapter only)

The adapter maps exit code plus stderr text to its own error enum (table-driven, tested against the fake). Core only sees: invalid or unsupported link, media unavailable, network, tool missing or failed, cancelled.
