# 🚀 Getting started

You can use ACORN in a browser, on the command line, or in CI. All three read the same files. For background on the concepts behind them, see [Concepts](concepts/).

## Start in your browser

Nothing to install: **[open the workspace](../)** and select **Try Sample Data**, or [open your own files](browser/open-data.md).

![The Home page of the browser workspace](_assets/browser/home.webp)

The [browser workspace](browser/) checks, formats and converts records, shows how they connect, and makes presentations. Your files stay on your device unless you choose to send something. Use the command line when you want PDF or PowerPoint export, or want to automate the work.

## Run ACORN in CI

If you only need automated validation or publishing, use the [example `.gitlab-ci.yml`](https://code.ornl.gov/research-enablement/templates/-/blob/main/bucket.gitlab-ci.yml). You do not need to install anything on your own computer.

## Install the command line

Choose one method from the table below.

### Choose an installation method

| User or environment | Recommended option | Best when… |
| --- | --- | --- |
| CI pipeline | [CI template](https://code.ornl.gov/research-enablement/templates/-/blob/main/bucket.gitlab-ci.yml) | You only need automated validation or publishing; no local installation is required. |
| Windows workstation | [Scoop](#install-with-scoop-windows-only) | You want straightforward installation and upgrades. |
| macOS workstation | [Homebrew](#install-with-homebrew-linux-and-macos) | You want a managed installation; standalone macOS binaries are not available. |
| Linux workstation | [AppImage](#run-the-appimage-linux), [Debian package](#install-the-debian-package-linux), [Homebrew](#install-with-homebrew-linux-and-macos), or a [pre-compiled binary](#download-pre-compiled-binary) | Use an AppImage without installation, a Debian package for system integration, Homebrew for managed upgrades, or the binary for minimal dependencies. |
| Rust developer | [Cargo](#install-with-cargo) | Rust is already installed or you want a source-built executable. |
| Containerized environment | [Docker or Podman](#run-inside-a-container) | You want isolation, reproducibility, or a pinned ACORN version. |
| ACORN contributor | [Install from source](#install-from-source) | You plan to modify, test, or debug ACORN itself. |

### Install with Scoop (Windows only)

> Use this if you are on Windows and want straightforward `scoop update` upgrades.

- Ensure you have [Scoop](https://scoop.sh/) installed.
- Open your terminal and add the extras bucket to Scoop
    ```sh
    scoop bucket add extras
    ```
- Run the following command to install ACORN
    ```sh
    scoop install acorn
    ```
- After installation, you can verify the installation by running:
    ```sh
    acorn help
    ```
- You can keep ACORN up to date with Scoop by running:
    ```sh
    scoop update acorn
    ```

### Install with Homebrew (Linux and macOS)

> Use this if you are on macOS or Linux and want a managed install via `brew`.

- Add the custom tap:
    ```sh
    brew tap ornl/acorn https://code.ornl.gov/research-enablement/homebrew-acorn.git/
    ```
- Trust the custom tap:
    ```sh
    brew trust ornl/acorn
    ```
- Install ACORN:
    ```sh
    brew install acorn-cli
    ```
- Verify installation:
    ```sh
    acorn help
    ```
- Upgrade to the latest version:
    ```sh
    brew update
    brew upgrade acorn-cli
    ```
### Install with Cargo

> Use this if you already have Rust and Cargo or want a source-built binary.

- Ensure you have Rust and Cargo installed. If not, you can install them using [rustup.rs](https://rustup.rs/).
- Open your terminal and run the following command to install ACORN
    ```sh
    cargo install --locked acorn-cli
    ```
- After installation, you can verify the installation by running:
    ```sh
    acorn help
    ```

### Run inside a container

> Use this if you want isolation or a pinned version without a local install.

- Ensure you have Docker[^oci] installed.
- Pull the latest ACORN image with Docker[^oci]
    ```sh
    docker pull savannah.ornl.gov/research-enablement/acorn/runner
    ```
- Run ACORN using Docker[^oci]
    ```sh
    docker run --rm savannah.ornl.gov/research-enablement/acorn/runner help
    ```

> [!TIP]
> You will probably need to mount a volume to use ACORN with your local files. For example:
> ```sh
> docker run --rm -v $(pwd):/data savannah.ornl.gov/research-enablement/acorn/runner:latest check /data/project
> ```

### Run the AppImage (Linux)

> Use this if you want one portable file with both the command-line and terminal interfaces.

- Download the AppImage for your architecture from the [ACORN GitLab Releases page](https://code.ornl.gov/research-enablement/acorn/-/releases):
    - x86_64: `acorn-v<version>-x86_64.AppImage`
    - ARM64: `acorn-v<version>-aarch64.AppImage`
- Download its adjacent `.sha256` file and verify it before running:
    ```sh
    sha256sum -c acorn-v<version>-<architecture>.AppImage.sha256
    chmod +x acorn-v<version>-<architecture>.AppImage
    ```
- Launch without arguments to open the terminal interface, or pass any ordinary ACORN arguments:
    ```sh
    ./acorn-v<version>-<architecture>.AppImage
    ./acorn-v<version>-<architecture>.AppImage check /path/to/project
    ```

### Install the Debian package (Linux)

> Use this on Debian, Ubuntu, or a compatible distribution when you want `/usr/bin/acorn` managed by the system package database.

- Download the package and its `.sha256` file from the [ACORN GitLab Releases page](https://code.ornl.gov/research-enablement/acorn/-/releases):
    - amd64: `acorn_<version>-1_amd64.deb`
    - ARM64: `acorn_<version>-1_arm64.deb`
- Verify and install the local package:
    ```sh
    sha256sum -c acorn_<version>-1_<architecture>.deb.sha256
    sudo apt install ./acorn_<version>-1_<architecture>.deb
    acorn --version
    ```

The downloaded filename begins with `acorn_`; the package database records it as `acorn-cli`, and the installed command is `acorn`. These direct downloads do not configure an APT repository or automatic updates.

Debian's unrelated `node-acorn` package installs a command with the same name. The ACORN package declares that conflict, so APT may remove `node-acorn` when installing `acorn-cli`.

### Download pre-compiled binary

> Use this if you want a single binary with minimal dependencies.

- Download the latest release from the [ACORN GitLab Releases page](https://code.ornl.gov/research-enablement/acorn/-/releases)
    - 🪟 Windows
        - Open a PowerShell terminal, visit the releases page to find the latest version, and run:
            ```powershell
            irm -OutFile acorn.exe -Uri https://code.ornl.gov/api/v4/projects/16689/packages/generic/x86_64-pc-windows-gnu/v<version>/acorn.exe
            ```
        - Test the downloaded executable:
            ```powershell
            .\acorn.exe help
            ```
    - 🐧 Linux
        - Open a terminal, visit the releases page to find the latest version, and run:
            ```sh
            curl -LO https://code.ornl.gov/api/v4/projects/16689/packages/generic/x86_64-unknown-linux-musl/v<version>/acorn
            ```
        - Make the downloaded file executable:
            ```sh
            chmod +x acorn
            ```
        - Test the downloaded executable:
            ```sh
            acorn help
            ```
    - 🍎 macOS
        - Standalone macOS binaries are not currently published. Use the [Homebrew](#install-with-homebrew-linux-and-macos), [Cargo](#install-with-cargo), or [source](#install-from-source) installation above.

### Install from source

> Use this if you are contributing to ACORN itself.

- Clone the ACORN repository
    ```sh
    git clone https://code.ornl.gov/research-enablement/acorn.git
    cd acorn
    ```
- Install `acorn` command
    ```sh
    cargo install --locked --path ./crates/acorn-cli
    ```
- After installation, you can verify the installation by running:
    ```sh
    acorn help
    ```

<p class="acorn-next"><strong>Next stop:</strong>&nbsp;Check your first record in the <a href="learn/quick-quest.md">Quick Quest</a>.</p>

[^oci]: These instructions will work with any OCI-compliant container runtime, such as [Docker](https://www.docker.com/get-started) or [Podman](https://podman.io/).
