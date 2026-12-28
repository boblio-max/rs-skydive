# RS Skydive

Rust-first desktop automation and accessibility workspace. The first Layrs
vertical slice uses xa11y for native GUI automation and G4F as the
vision-language reasoning provider.

## Architecture

- Rust / xa11y owns application discovery, accessibility-tree inspection,
  screenshots, selector resolution, and all GUI actions.
- G4F receives the user's task, current screenshot, and xa11y accessibility
  tree. It proposes one structured action at a time.
- Rust validates each proposal against a narrow action allowlist and asks for
  explicit terminal approval before execution.
- The loop brings the selected application window to the foreground, observes it again after each approved action, and saves each screenshot as an artifact.

The Python file in provider/ is only a G4F compatibility bridge because G4F's
supported client is Python-based. It does not control the GUI.

## Build

Install a recent stable Rust toolchain. From the repository root:

    cargo build --workspace

Install G4F:

    python -m pip install -r provider/requirements.txt

## Use

List applications visible to the accessibility API:

    cargo run -p maincontrol -- list-apps

Inspect an application's accessibility tree:

    cargo run -p maincontrol -- inspect Notepad

Capture the desktop:

    cargo run -p maincontrol -- screenshot

Run a task against the foreground application:

    cargo run -p maincontrol -- agent "Explain the text in the open document"

Or select an application explicitly:

    cargo run -p maincontrol -- agent "Type a short greeting" --app Notepad --steps 5

Every model-proposed action requires an explicit y approval. Declining stops
the run. The agent is capped at 20 steps per invocation.

## G4F configuration

The bridge uses G4F Client vision input. Provider/model support for images
varies, so select a vision-capable provider if the default does not accept
screenshots.

PowerShell:

    $env:LAYRS_G4F_PROVIDER = "GeminiPro"
    $env:LAYRS_G4F_MODEL = "auto"

Bash:

    export LAYRS_G4F_PROVIDER=GeminiPro
    export LAYRS_G4F_MODEL=auto

Optional overrides:
- LAYRS_G4F_BRIDGE: path to provider/g4f_bridge.py
- PYTHON: Python executable (defaults to python on Windows and python3 elsewhere)

Screenshots are saved under artifacts/ for inspection and debugging.

## Initial scope and limitations

Supported semantic actions: press, focus, toggle, select, expand, collapse,
scroll_into_view, type_text, and set_value.

There is no arbitrary shell execution, coordinate-based model action, or
unattended action mode. Cross-platform behavior depends on host OS accessibility
permissions and the application's accessibility implementation.
