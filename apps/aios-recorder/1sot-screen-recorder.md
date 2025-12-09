# AIOS Recorder – One Source of Truth (v0.0.1)

**Status:** prototype, working  
**Last updated:** 2025-12-06  
**Owner:** AIOS UI layer (glass framework)  
**Scope:** simple screen recorder front-end for `wf-recorder` using AIOS Glass UI

---

## 1. Location & Structure

- Workspace: `~/aios-ui`
- App crate: `apps/aios-recorder`
- Depends on:
  - `crates/aios-ui-core` (glass window + header, theming)
  - `crates/aios-ui-widgets` (vstack, hstack, buttons, labels, text input)
  - `crates/aios-theme-core` (colors)
- Entry:
  - `apps/aios-recorder/src/main.rs`
  - `fn main()` calls `aios_ui_core::run_glass_app(...)`

---

## 2. External Dependencies

**Runtime requirements:**

- Wayland session (AIOS Wayfire)
- `wf-recorder` installed and on `PATH`
- `~/Videos` directory is used for output (created automatically if missing)

**Tools used:**

- `wf-recorder -l`
  - To enumerate available outputs (monitors)
- `wf-recorder -o <OUTPUT> -f <PATH>`
  - To record selected output to file

No config file or external settings yet. All behaviour is currently hard-coded in the app.

---

## 3. UX Overview (v0.0.1)

Window: **“AIOS Recorder”** (glass-styled, undecorated, custom header from `aios-ui-core`).

Body (built with `aios-ui-widgets`):

1. `glass_section_header("Screen Recorder")`
2. `glass_label_mono` listing **available outputs**, e.g.:

   ```text
   Available outputs:
   1: eDP-1
   2: DP-2
glass_label_mono("Output to record (name or number):")

glass_text_input() for user to enter either:

numeric index (1-based)

or exact output name (e.g. DP-2)

glass_label_mono status line

initial: Status: Idle

Button row (hstack()):

glass_button_primary("Start Recording")

glass_button_ghost("Stop") (initially disabled)

4. Behaviour & State Model
4.1 Startup
On build_ui:

Runs wf-recorder -l.

Parses stdout:

Skips empty lines and any header like "Available outputs".

For each line, extracts output name:

If line contains Name: <NAME> Description: ..., take <NAME>.

Else, use the trimmed line as-is.

Stores extracted names in Rc<RefCell<Vec<String>>> (outputs).

Builds display string enumerating outputs:

text
Copy code
Available outputs:
1: <name_1>
2: <name_2>
...
If enumeration fails or no outputs found:

Shows Available outputs: (none detected).

4.2 Recording State
Internal shared state:

rust
Copy code
Rc<RefCell<Option<(Child, String)>>>
// (running wf-recorder child, output_path)
Buttons:

Start:

Enabled when recording_state == None.

Stop:

Enabled when recording_state == Some(...).

4.3 Start Recording Flow
When Start is clicked:

If recording_state.is_some() → no-op.

Read output selection from text input:

Empty → status: Status: Please enter an output (name or number).

Resolve selection against outputs:

If input parses as usize (N):

If N == 0 or N > outputs.len() → status: Status: Invalid output index.

Else resolved_output = outputs[N-1].clone().

Else treat as name:

If exact match in outputs → use that.

Else → status: Status: Invalid output name.

Build output file path:

Base dir = ~/Videos (created via create_dir_all if missing).

Filename = aios-recording-<UNIX_SECS>.mp4

Example: /home/robert/Videos/aios-recording-1764875251.mp4

Spawn wf-recorder:

rust
Copy code
wf-recorder -o <resolved_output> -f <output_path>
stdin / stdout set to null

stderr kept visible for now (debugging)

On successful spawn:

recording_state = Some((child, output_path.clone()))

Status: Status: Recording <resolved_output> -> <output_path>

Start disabled, Stop enabled

On spawn error:

Status: Error starting wf-recorder: <err>

Log via eprintln!

4.4 Stop Recording Flow
When Stop is clicked:

If recording_state == None → no-op.

Take (child, path) from state.

Send SIGINT to child (graceful stop).

Wait on child (child.wait()).

Status: Status: Saved to <path>

Reset recording_state = None.

Start enabled, Stop disabled.

5. Current Limitations
No quality settings:

wf-recorder is called with default quality (no -r, -p, -b:v, etc.).

No audio capture:

No -a, no mic selection.

No region/window selection:

Always captures full selected output.

No persistent configuration file:

FPS, codec, pixel format, bitrate, etc. are not configurable yet.

No history UI:

Recordings are written into ~/Videos, but the app does not list or manage them.

No error popups:

Errors are shown in status line and stderr only.

6. Future Directions (Recorder v0.1+)
Config & Quality

Introduce config file (e.g. ~/.config/aios/recorder.toml):

toml
Copy code
[recorder]
fps = 60
pixel_format = "rgb"
codec = "h264"
bitrate_kbps = 12000
Map config → additional wf-recorder args:

-r <FPS>

-p <pixel_format>

-c <codec>

-b:v <bitrate_kbps>k

UI Enhancements

Output selection UI:

Replace manual text input with:

dropdown / list of outputs, or

clickable tiles per monitor.

Recording indicators:

timer

“REC” indicator / red dot

Settings panel:

preset quality modes (Normal / High / Lossless)

audio input toggle (once implemented)

Features

Audio capture:

mic/system sound via wf-recorder flags.

Region/window capture:

integration with region selection tool (e.g. slurp).

Recording history:

list recent recordings from ~/Videos

open/rename/delete actions

Plugin architecture:

hooks or modules for:

overlays

watermark

streaming backends

AI integration (e.g. automatic clip detection)

7. Invariants
aios-recorder must not crash the session if wf-recorder is missing or fails:

failure is surfaced in status text + stderr only.

aios-recorder is responsible only for:

output selection

spawning/stopping wf-recorder

showing basic status

All window chrome + theming is delegated to AIOS Glass UI:

no direct GTK headerbars

uses run_glass_app and widgets only (no raw gtk4 styling in app code).