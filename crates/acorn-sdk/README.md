# acorn-sdk

Shared parts of [ACORN](https://acorn.ornl.gov) for other Rust programs. Every part is an optional feature, and none is on by default.

| Feature | What it adds | Runs in a browser |
| --- | --- | --- |
| `args` | Help colors, and the shared `clap` options: verbosity, output format, shell completions, dry run and offline | No |
| `assets` | The ACORN acorn, and the logos of Oak Ridge National Laboratory (ORNL) and the U.S. Department of Energy (DOE) | Yes |
| `logging` | A runner that logs to standard error, reports failures and returns a named exit code. Includes `terminal` | No |
| `terminal` | Status labels, pipe detection, and reading and writing the standard streams | No |

```shell
cargo add acorn-sdk --features assets
```

Each drawing is stored once, and can be written in any color and with any label:

```rust
# #[cfg(feature = "assets")] {
use acorn_sdk::assets::{Color, LEAF};

let leaf = LEAF.to_svg(Color::new(0x00, 0x66, 0x2C), "Home");
assert!(leaf.contains("fill=\"#00662C\""));
assert!(leaf.contains("<title>Home</title>"));
# }
```

## Command-line apps

```shell
cargo add acorn-sdk --features args,logging,terminal
```

`logging::run` starts logging, runs the program and turns its result into an exit code. Results go to standard output and everything else goes to standard error, so piped output stays clean. The app chooses the name of the variable that overrides its log level:

```rust
# #[cfg(all(feature = "logging", feature = "terminal"))] {
use acorn_sdk::logging::{self, LevelFilter};
use acorn_sdk::terminal::write_stdout;

let code = logging::run("SPROUT_LOG_LEVEL", LevelFilter::WARN, || {
    write_stdout("done\n");
    Ok(())
});
# assert_eq!(code, std::process::ExitCode::SUCCESS);
# }
```

## Logos

The MIT license covers the code, not the use of the ORNL and DOE logos. They belong to their owners. Read the [image notices](https://code.ornl.gov/research-enablement/acorn/-/blob/main/crates/acorn-sdk/assets/NOTICE.md) before you show one.
