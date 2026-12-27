# App and image SDK

`acorn-sdk` gives other Rust programs ACORN's shared images and the parts a command-line app needs to look and behave like `acorn`. Every part is an optional feature, and none is on by default.

> [!NOTE]
> `acorn-sdk` is not on crates.io yet. Until it is, add `--git https://code.ornl.gov/research-enablement/acorn` to the `cargo add` commands below.

| Feature | What it adds | Runs in a browser |
| --- | --- | --- |
| `args` | Help colors, and the shared `clap` options: verbosity, output format, shell completions, dry run and offline | No |
| `assets` | The ACORN acorn, and the logos of Oak Ridge National Laboratory (ORNL) and the U.S. Department of Energy (DOE) | Yes |
| `logging` | A runner that logs to standard error, reports failures and returns a named exit code. Includes `terminal` | No |
| `terminal` | Status labels, pipe detection, and reading and writing the standard streams | No |

## Start a command-line app

With an AI agent, run [`acorn skill`](../cli-reference/commands/skill.md), give the agent the prompt it copies, and describe the app you want. The skill holds a complete starter app built on this crate, with tests.

To add the crate to an app yourself:

```sh
cargo add acorn-sdk --features args,logging,terminal
cargo add clap --features derive
```

This is a whole app, with colored help, `-v` and `-q` for the log level, and shell completions:

```rust,ignore
use acorn_sdk::args::{styles, Completions, Verbosity};
use acorn_sdk::{logging, terminal::write_stdout};
use clap::Parser;
use std::process::ExitCode;

/// Say hello
#[derive(Parser)]
#[command(version, about, styles = styles(135))]
struct Arguments {
    #[command(flatten)]
    completions: Completions,
    #[command(flatten)]
    verbose: Verbosity,
}
fn main() -> ExitCode {
    let args = Arguments::parse();
    let level = args.verbose.tracing_level_filter();
    logging::run("SPROUT_LOG_LEVEL", level, || {
        write_stdout(args.completions.script::<Arguments>().unwrap_or_else(|| "hello\n".to_string()));
        Ok(())
    })
}
```

The app keeps its own identity. You choose the main color, a number from the 256-color palette, and the name of the variable that overrides the log level.

Results go to standard output and everything else goes to standard error, so piped output stays clean. When the program returns an error, `logging::run` logs it and exits with `exitcode::SOFTWARE` (70). `clap` exits with 2 when the arguments are wrong.

`logging::run` writes messages as they are, so that status labels keep their color. Pass text from files, networks or users through `terminal::escape_controls` before you log it.

Add only the options your app acts on. `Completions`, `DryRun`, `Format` and `Offline` are separate types, so a command never lists a flag that does nothing.

## Use an image

```sh
cargo add acorn-sdk --features assets
```

| Constant | Image | Stored as |
| --- | --- | --- |
| `ACORN` | The ACORN acorn | SVG |
| `LEAF` | Oak Ridge National Laboratory leaf | SVG |
| `ORNL_LOGO` | Oak Ridge National Laboratory logo, white | SVG |
| `DOE_LOGO` | U.S. Department of Energy logo, white, 1350 by 387 pixels, for print | PNG |
| `DOE_LOGO_SMALL` | The same logo at 335 by 96 pixels, for files that must stay small | PNG |

Each one has its bytes, its file type and text that describes it to people who cannot see it. A drawing is stored once and can be written in any color, with any label:

```rust,ignore
use acorn_sdk::assets::{Color, LEAF};

let leaf = LEAF.to_svg(Color::new(0x00, 0x66, 0x2C), "Home");
```

> [!IMPORTANT]
> The MIT license covers the code and the ACORN acorn, not the use of the ORNL and DOE logos. Those belong to their owners. Ask the owner before you show one, and do not suggest an endorsement. The [image notices](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-sdk/assets/NOTICE.md) list each file.
