#!make
-include .env

WAZA ?= waza
SKILL ?=
WAZA_MODEL ?=

.DEFAULT_GOAL := setup

abw-checklist: ## Generate the printable acceptance PDF and ABW worksheet reference.
	@$(PDF_PYTHON) crates/acorn-desktop/acceptance/build-checklist.py

abw-checklist-render: abw-checklist ## Render acceptance PDF pages for visual inspection (requires Poppler).
	@mkdir -p tmp/pdfs/abw-checklist
	@pdftoppm -scale-to 1150 -png output/pdf/abw-acceptance-checklist.pdf tmp/pdfs/abw-checklist/page

abw-plan-check: ## Validate ABW and the surrounding planning wiki.
	@python3 .agents/skills/planning/scripts/validate_wiki.py .

acorn-clean: ## Remove ACORN Docker images from the local registry.
	@docker rmi -f acorn:$(VERSION)
	@docker rmi -f acorn:latest
	@docker rmi -f $(REGISTRY)/acorn/runner:$(VERSION)
	@docker rmi -f $(REGISTRY)/acorn/runner:latest
	@docker rmi -f jhwohlgemuth/acorn:$(VERSION)
	@docker rmi -f jhwohlgemuth/acorn:latest
	@docker rmi -f ghcr.io/jhwohlgemuth/acorn:$(VERSION)
	@docker rmi -f ghcr.io/jhwohlgemuth/acorn:latest

acorn-image: acorn-image-amd64 acorn-image-arm64 ## Build the ACORN Docker images on native builders.

acorn-image-amd64: ## Build the AMD64 ACORN Docker image on oklahoma.
	@docker --context $(IMAGE_AMD64_CONTEXT) build $(IMAGE_BUILD_CACHE) --platform linux/amd64 --build-arg DOCKER_HUB_REGISTRY=$(DOCKER_HUB_REGISTRY) --build-arg RUST_VERSION=$(RUST_VERSION) -t acorn:$(VERSION) -t acorn:$(VERSION)-amd64 -t acorn:latest -t $(ACORN_IMAGE_AMD64) -t $(ACORN_DOCKER_AMD64) -t $(ACORN_GHCR_AMD64) -f Dockerfile .

acorn-image-arm64: ## Build the ARM64 ACORN Docker image on dante.
	@docker --context $(IMAGE_ARM64_CONTEXT) build $(IMAGE_BUILD_CACHE) --platform linux/arm64 --build-arg DOCKER_HUB_REGISTRY=$(DOCKER_HUB_REGISTRY) --build-arg RUST_VERSION=$(RUST_VERSION) -t acorn:$(VERSION)-arm64 -t $(ACORN_IMAGE_ARM64) -t $(ACORN_DOCKER_ARM64) -t $(ACORN_GHCR_ARM64) -f Dockerfile .

acorn-push: acorn-push-savannah acorn-push-docker acorn-push-ghcr ## Push the ACORN images to all configured registries.

acorn-push-amd64: ## Push AMD64 ACORN image tags.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(ACORN_IMAGE_AMD64)
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(ACORN_DOCKER_AMD64)
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(ACORN_GHCR_AMD64)

acorn-push-arm64: ## Push ARM64 ACORN image tags.
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(ACORN_IMAGE_ARM64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(ACORN_DOCKER_ARM64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(ACORN_GHCR_ARM64)

acorn-push-docker: ## Push ACORN images to Docker Hub.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(ACORN_DOCKER_AMD64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(ACORN_DOCKER_ARM64)
	@docker buildx imagetools create --tag jhwohlgemuth/acorn:$(VERSION) --tag jhwohlgemuth/acorn:latest $(ACORN_DOCKER_AMD64) $(ACORN_DOCKER_ARM64)

acorn-push-ghcr: ## Push ACORN images to GitHub Container Registry.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(ACORN_GHCR_AMD64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(ACORN_GHCR_ARM64)
	@docker buildx imagetools create --tag ghcr.io/jhwohlgemuth/acorn:$(VERSION) --tag ghcr.io/jhwohlgemuth/acorn:latest $(ACORN_GHCR_AMD64) $(ACORN_GHCR_ARM64)

acorn-push-savannah: ## Push ACORN images to the Savannah registry.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(ACORN_IMAGE_AMD64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(ACORN_IMAGE_ARM64)
	@docker buildx imagetools create --tag $(REGISTRY)/acorn/runner:$(VERSION) --tag $(REGISTRY)/acorn/runner:latest $(ACORN_IMAGE_AMD64) $(ACORN_IMAGE_ARM64)

acornd-build-linux-amd64: ## Build paired AMD64 Linux daemon release binaries.
	@$(MUSL_BUILD) --release --package acorn-cli --package acorn-daemon --target $(DEFAULT_TARGET)
	@mkdir -p "bin/acornd-staging/$(DEFAULT_TARGET)"
	@cp "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_TARGET)/release/acorn" "bin/acornd-staging/$(DEFAULT_TARGET)/acorn"
	@cp "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_TARGET)/release/acornd" "bin/acornd-staging/$(DEFAULT_TARGET)/acornd"

acornd-build-linux-arm64: ## Build paired ARM64 Linux daemon release binaries.
	@$(MUSL_BUILD) --release --package acorn-cli --package acorn-daemon --target $(DEFAULT_ARM64_TARGET)
	@mkdir -p "bin/acornd-staging/$(DEFAULT_ARM64_TARGET)"
	@cp "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_ARM64_TARGET)/release/acorn" "bin/acornd-staging/$(DEFAULT_ARM64_TARGET)/acorn"
	@cp "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_ARM64_TARGET)/release/acornd" "bin/acornd-staging/$(DEFAULT_ARM64_TARGET)/acornd"

acornd-build-windows-amd64: ## Cross-build paired AMD64 Windows MSVC daemon release binaries with cargo-xwin.
	@CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_RUSTFLAGS="-C target-feature=+crt-static" cargo xwin build --release --package acorn-cli --package acorn-daemon --target $(ACORND_WINDOWS_TARGET)
	@pwsh -NoProfile -File scripts/check-windows-runtime.ps1 -Binary "$(ARTIFACT_TARGET_DIR)/$(ACORND_WINDOWS_TARGET)/release/acorn.exe" -Objdump x86_64-w64-mingw32-objdump
	@pwsh -NoProfile -File scripts/check-windows-runtime.ps1 -Binary "$(ARTIFACT_TARGET_DIR)/$(ACORND_WINDOWS_TARGET)/release/acornd.exe" -Objdump x86_64-w64-mingw32-objdump
	@mkdir -p "bin/acornd-staging/$(ACORND_WINDOWS_TARGET)"
	@cp "$(ARTIFACT_TARGET_DIR)/$(ACORND_WINDOWS_TARGET)/release/acorn.exe" "bin/acornd-staging/$(ACORND_WINDOWS_TARGET)/acorn.exe"
	@cp "$(ARTIFACT_TARGET_DIR)/$(ACORND_WINDOWS_TARGET)/release/acornd.exe" "bin/acornd-staging/$(ACORND_WINDOWS_TARGET)/acornd.exe"

acornd-bundle-linux-amd64: acornd-build-linux-amd64 ## Sign and verify the paired AMD64 daemon bundle.
	@sh scripts/package-acornd.sh "$(VERSION)" "$(DEFAULT_TARGET)" "bin/acornd-staging/$(DEFAULT_TARGET)/acorn" "bin/acornd-staging/$(DEFAULT_TARGET)/acornd" bin

acornd-bundle-linux-arm64: acornd-build-linux-arm64 ## Sign and verify the paired ARM64 daemon bundle.
	@sh scripts/package-acornd.sh "$(VERSION)" "$(DEFAULT_ARM64_TARGET)" "bin/acornd-staging/$(DEFAULT_ARM64_TARGET)/acorn" "bin/acornd-staging/$(DEFAULT_ARM64_TARGET)/acornd" bin

# RUSTSEC-2026-0367/0368/0369/0429/0545/0546/0547/0548: zip 8 via chromiumoxide_fetcher, which only unpacks the pinned
# Chrome for Testing archive from Google's CDN. Reviewed exception; recheck for a zip 9 fetcher (workspace-dependency-audit AUD-06).
audit: ## Run dependency and security audits for the project.
	@cargo +nightly udeps
	@cargo audit \
		--ignore RUSTSEC-2020-0071 \
		--ignore RUSTSEC-2023-0071 \
		--ignore RUSTSEC-2024-0388 \
		--ignore RUSTSEC-2024-0436 \
		--ignore RUSTSEC-2025-0056 \
		--ignore RUSTSEC-2025-0134 \
		--ignore RUSTSEC-2025-0141 \
		--ignore RUSTSEC-2026-0009 \
		--ignore RUSTSEC-2026-0037 \
		--ignore RUSTSEC-2026-0044 \
		--ignore RUSTSEC-2026-0045 \
		--ignore RUSTSEC-2026-0046 \
		--ignore RUSTSEC-2026-0047 \
		--ignore RUSTSEC-2026-0048 \
		--ignore RUSTSEC-2026-0049 \
		--ignore RUSTSEC-2026-0097 \
		--ignore RUSTSEC-2026-0098 \
		--ignore RUSTSEC-2026-0099 \
		--ignore RUSTSEC-2026-0104 \
		--ignore RUSTSEC-2026-0367 \
		--ignore RUSTSEC-2026-0368 \
		--ignore RUSTSEC-2026-0369 \
		--ignore RUSTSEC-2026-0429 \
		--ignore RUSTSEC-2026-0545 \
		--ignore RUSTSEC-2026-0546 \
		--ignore RUSTSEC-2026-0547 \
		--ignore RUSTSEC-2026-0548
# 	@cargo deny check

bench: lint ## Benchmark the library and related crates.
	@cargo bench --package acorn-analysis --benches $(BENCH_ARGS)
	@cargo bench --package acorn-lib --features analysis --benches $(BENCH_ARGS)

bench-baseline: ## Save a benchmark baseline for future comparisons.
	@$(MAKE) bench BENCH_ARGS="-- --save-baseline $(BENCH_BASELINE)"

bench-compare: ## Compare current benchmarks against the saved baseline.
	@$(MAKE) bench BENCH_ARGS="-- --baseline $(BENCH_BASELINE)"

bench-report: ## Build a benchmark summary report from stored results.
	@cargo xtask benchmark-history build "$(ARTIFACT_TARGET_DIR)/criterion" "$(BENCH_OUTPUT)" $(if $(BENCH_HISTORY),"$(BENCH_HISTORY)")

book: ## Build the documentation site with mdBook.
	@mdbook clean docs
	@mdbook build docs

book-pages: ## Build the documentation site into the Pages artifact's docs directory.
	@rm -rf $(WEB_PUBLIC)/docs
	@mdbook build docs --dest-dir "$(CURDIR)/$(WEB_PUBLIC)/docs"
	@test -f $(WEB_PUBLIC)/docs/index.html

book-write: ## Serve the documentation site locally for preview.
	@mdbook serve --open docs

bucket-clean: ## Remove bucket Docker images from the local registry.
	@docker rmi -f bucket:$(VERSION)
	@docker rmi -f bucket:latest
	@docker rmi -f $(REGISTRY)/bucket/runner:$(VERSION)
	@docker rmi -f $(REGISTRY)/bucket/runner:latest
	@docker rmi -f jhwohlgemuth/bucket:$(VERSION)
	@docker rmi -f jhwohlgemuth/bucket:latest
	@docker rmi -f ghcr.io/jhwohlgemuth/bucket:$(VERSION)
	@docker rmi -f ghcr.io/jhwohlgemuth/bucket:latest

bucket-image: bucket-image-amd64 bucket-image-arm64 ## Build the bucket Docker images on native builders.

bucket-image-amd64: acorn-image-amd64 ## Build the AMD64 bucket Docker image on oklahoma.
	@docker --context $(IMAGE_AMD64_CONTEXT) build $(IMAGE_BUILD_CACHE) --platform linux/amd64 --build-arg DOCKER_HUB_REGISTRY=$(DOCKER_HUB_REGISTRY) --build-arg ACORN_IMAGE=acorn:$(VERSION)-amd64 -t bucket:$(VERSION) -t bucket:$(VERSION)-amd64 -t bucket:latest -t $(BUCKET_IMAGE_AMD64) -t $(BUCKET_DOCKER_AMD64) -t $(BUCKET_GHCR_AMD64) -f Dockerfile.bucket .

bucket-image-arm64: acorn-image-arm64 ## Build the ARM64 bucket Docker image on dante.
	@docker --context $(IMAGE_ARM64_CONTEXT) build $(IMAGE_BUILD_CACHE) --platform linux/arm64 --build-arg DOCKER_HUB_REGISTRY=$(DOCKER_HUB_REGISTRY) --build-arg ACORN_IMAGE=acorn:$(VERSION)-arm64 -t bucket:$(VERSION)-arm64 -t $(BUCKET_IMAGE_ARM64) -t $(BUCKET_DOCKER_ARM64) -t $(BUCKET_GHCR_ARM64) -f Dockerfile.bucket .

bucket-push: bucket-push-savannah bucket-push-docker bucket-push-ghcr ## Push the bucket images to all configured registries.

bucket-push-amd64: ## Push AMD64 bucket image tags.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(BUCKET_IMAGE_AMD64)
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(BUCKET_DOCKER_AMD64)
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(BUCKET_GHCR_AMD64)

bucket-push-arm64: ## Push ARM64 bucket image tags.
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(BUCKET_IMAGE_ARM64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(BUCKET_DOCKER_ARM64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(BUCKET_GHCR_ARM64)

bucket-push-docker: ## Push bucket images to Docker Hub.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(BUCKET_DOCKER_AMD64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(BUCKET_DOCKER_ARM64)
	@docker buildx imagetools create --tag jhwohlgemuth/bucket:$(VERSION) --tag jhwohlgemuth/bucket:latest $(BUCKET_DOCKER_AMD64) $(BUCKET_DOCKER_ARM64)

bucket-push-ghcr: ## Push bucket images to GitHub Container Registry.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(BUCKET_GHCR_AMD64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(BUCKET_GHCR_ARM64)
	@docker buildx imagetools create --tag ghcr.io/jhwohlgemuth/bucket:$(VERSION) --tag ghcr.io/jhwohlgemuth/bucket:latest $(BUCKET_GHCR_AMD64) $(BUCKET_GHCR_ARM64)

bucket-push-savannah: ## Push bucket images to the Savannah registry.
	@docker --context $(IMAGE_AMD64_CONTEXT) push $(BUCKET_IMAGE_AMD64)
	@docker --context $(IMAGE_ARM64_CONTEXT) push $(BUCKET_IMAGE_ARM64)
	@docker buildx imagetools create --tag $(REGISTRY)/bucket/runner:$(VERSION) --tag $(REGISTRY)/bucket/runner:latest $(BUCKET_IMAGE_AMD64) $(BUCKET_IMAGE_ARM64)

brand-images: ## Write the copies of shared images that the docs need from crates/acorn-sdk/assets.
	@python3 scripts/sync-brand-images.py

brand-images-check: ## Check that every shared image has one source in crates/acorn-sdk/assets.
	@python3 -m unittest discover -s scripts/tests -p 'test_sync_brand_images.py'
	@python3 scripts/sync-brand-images.py --check

build: ## Build release binaries for the CLI.
ifeq ($(OS),Windows_NT)
	@$(CLEAN_BIN_CMD)
	@pwsh -Command New-Item -ItemType Directory -Path ".\bin" -Force
	@cargo build --release --package acorn-cli --target $(DEFAULT_WINDOWS_TARGET)
	@pwsh -NoProfile -File scripts/check-windows-runtime.ps1 -Binary "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_WINDOWS_TARGET)/release/acorn.exe"
	@pwsh -Command Move-Item -Path "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_WINDOWS_TARGET)/release/acorn.exe" -Destination "./bin/acorn-v${VERSION}.exe" -Force
else
	@$(CLEAN_BIN_CMD)
	@$(MAKE) build-linux-amd64 build-windows-amd64
endif

build-in-image: clean ## Build the project in a Docker image environment.
	@docker image inspect $(REGISTRY)/acorn/rust:$(VERSION) > /dev/null 2>&1 || $(MAKE) rust-image
	@MSYS_NO_PATHCONV=1 MSYS2_ARG_CONV_EXCL='*' docker run --rm -e CARGO_TARGET_DIR=/app/target/acorn -v "$(CURDIR):/app" -v acorn-target:/app/target -w /app $(REGISTRY)/acorn/rust:$(VERSION) make build

build-linux-amd64: ## Build the AMD64 Linux release binary.
	@mkdir -p ./bin
	@$(MUSL_BUILD) --release --package acorn-cli --target $(DEFAULT_TARGET)
	@cp $(ARTIFACT_TARGET_DIR)/$(DEFAULT_TARGET)/release/acorn ./bin/acorn-v$(VERSION)

build-linux-arm64: ## Build the ARM64 Linux release binary.
	@mkdir -p ./bin
	@$(MUSL_BUILD) --release --package acorn-cli --target $(DEFAULT_ARM64_TARGET)

build-wasm: ## Build and test the WebAssembly package.
	@wasm-pack build $(WASM_PACK_BUILD_ARGS) crates/acorn-wasm --target web --out-dir ../../target/acorn-wasm/pkg --out-name acorn
	@cp crates/acorn-wasm/web/webmcp.js crates/acorn-wasm/web/webmcp.d.ts target/acorn-wasm/pkg/
	@node -e 'const fs = require("node:fs"); const manifestPath = "target/acorn-wasm/pkg/package.json"; const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8")); const files = [...new Set([...manifest.files, "webmcp.d.ts", "webmcp.js"])].sort(); fs.writeFileSync(manifestPath, JSON.stringify({ ...manifest, files }, null, 2) + "\n");'
	@rm -rf target/acorn-wasm/webmcp
	@mkdir -p target/acorn-wasm/webmcp
	@cp crates/acorn-wasm/examples/webmcp/index.html crates/acorn-wasm/examples/webmcp/main.js crates/acorn-wasm/examples/webmcp/README.md crates/acorn-wasm/examples/webmcp/smoke.js target/acorn-wasm/webmcp/
	@$(MAKE) test-webmcp
	@$(MAKE) test-webmcp-package
	@wasm-pack test --node crates/acorn-wasm

build-windows-amd64: ## Build the AMD64 Windows release binary.
	@mkdir -p ./bin
	@cargo build --release --package acorn-cli --target $(DEFAULT_WINDOWS_TARGET)
	@pwsh -NoProfile -File scripts/check-windows-runtime.ps1 -Binary "$(ARTIFACT_TARGET_DIR)/$(DEFAULT_WINDOWS_TARGET)/release/acorn.exe" -Objdump x86_64-w64-mingw32-objdump
	@cp $(ARTIFACT_TARGET_DIR)/$(DEFAULT_WINDOWS_TARGET)/release/acorn.exe ./bin/acorn-v$(VERSION).exe

changelog: ## Generate the changelog from git tags and metadata.
	@git pull origin main --tags
	@git-cliff --output CHANGELOG.md --gitlab-token ${GITLAB_TOKEN}

changelog-release: ## Generate the latest release changelog entry.
	@git pull origin main --tags
	@git-cliff --output CHANGELOG.md --gitlab-token ${GITLAB_TOKEN} --latest

check: check-dependencies check-portable check-host ## Run the full validation suite for the project.

check-completions: ## Check ACORN shell completion files against the CLI.
	@set -eu; for entry in 'bash acorn.bash' 'fish acorn.fish' 'powershell _acorn.ps1' 'zsh _acorn'; do \
		set -- $$entry; \
		cargo run --quiet --bin acorn -- --show-completions "$$1" | cmp -s "completions/$$2" - || { echo "Outdated completion: completions/$$2" >&2; exit 1; }; \
	done

check-dependencies: ## Validate workspace dependency declarations and source linkage.
	@cargo fetch --locked
	@actual="$$(cargo-shear --version 2>/dev/null || echo 'not installed')"; \
		expected="Version: $(CARGO_SHEAR_VERSION)"; \
		test "$$actual" = "$$expected" || { \
			echo "cargo-shear $(CARGO_SHEAR_VERSION) is required ($$actual). Run: cargo install --force --locked cargo-shear@$(CARGO_SHEAR_VERSION)" >&2; \
			exit 1; \
		}
	@cargo-shear --locked --offline --deny-warnings

check-host: ## Validate host-side feature builds and dependency checks.
	@cargo check -p acorn-cmd --no-default-features
	@cargo check -p acorn-cmd --features shell-lint
	@cargo check -p acorn-host --no-default-features --features fs
	@cargo check -p acorn-host --no-default-features --features config
	@cargo check -p acorn-host --no-default-features --features http
	@cargo check -p acorn-host --no-default-features --features download
	@cargo check -p acorn-host --no-default-features --features source
	@cargo check -p acorn-host --no-default-features --features terminal
	@cargo check --manifest-path tests/downstream-host/Cargo.toml
	@$(SCRIPT_BASH) scripts/check-host-dependencies.sh
	@cargo check -p acorn-lib
	@cargo check -p acorn-lib --no-default-features --features std
	@cargo check -p acorn-lib --no-default-features --features acp
	@cargo check -p acorn-lib --no-default-features --features analysis
	@cargo check -p acorn-lib --no-default-features --features dataframe
	@cargo check -p acorn-lib --no-default-features --features diagnostics
	@cargo check -p acorn-lib --no-default-features --features exec
	@cargo check -p acorn-lib --no-default-features --features acp,analysis
	@cargo check -p acorn-lib --no-default-features --features acp,mcp-client
	@cargo check -p acorn-lib --no-default-features --features agentic,acp,analysis
	@cargo check -p acorn-lib --no-default-features --features mcp-client
	@cargo check -p acorn-lib --no-default-features --features agentic,mcp-client
	@cargo check -p acorn-lib --features std,analysis
	@cargo check -p acorn-cli

check-macos-unwind: ## Measure and enforce Darwin debug CLI and test unwind-section limits.
	@$(SCRIPT_BASH) scripts/check-macos-unwind.sh

check-portable: ## Validate portable/core feature builds and compatibility checks.
	@cargo check -p acorn-acre
	@cargo check -p acorn-acre --no-default-features --features alloc
	@cargo check -p acorn-assistant
	@cargo check -p acorn-assistant --no-default-features --features alloc
	@cargo check -p acorn-diff
	@cargo check -p acorn-diff --no-default-features --features alloc
	@cargo check -p acorn-core
	@cargo check -p acorn-core --no-default-features --features core
	@cargo check -p acorn-core --no-default-features --features alloc
	@cargo check -p acorn-core --no-default-features
	@cargo check -p acorn-schema
	@cargo check -p acorn-schema --no-default-features --features core
	@cargo check -p acorn-schema --no-default-features --features alloc
	@cargo check -p acorn-schema --no-default-features
	@cargo test -p acorn-schema --test portable_semantics
	@cargo test -p acorn-schema --no-default-features --features alloc --test portable_semantics
	@cargo check -p acorn-export
	@cargo check -p acorn-export --no-default-features --features alloc
	@cargo check -p acorn-sdk
	@cargo check -p acorn-sdk --features assets
	@cargo check -p acorn-analysis
	@cargo check -p acorn-analysis --no-default-features --features alloc
	@cargo check -p acorn-service
	@cargo check -p acorn-service --no-default-features --features alloc
	@cargo test -p acorn-service --no-default-features --features alloc
	@cargo check -p acorn-lib --no-default-features --features core
	@cargo check -p acorn-lib --no-default-features --features alloc
	@cargo check -p acorn-lib --no-default-features
	@$(MAKE) check-wasm
	@$(MAKE) build-wasm WASM_PACK_BUILD_ARGS=--dev
	@$(SCRIPT_BASH) scripts/check-portable-dependencies.sh

check-release-apps: ## Validate browser and desktop application publishing coverage.
	@cargo xtask check-release-apps
	@cargo test -p xtask application_release

check-release-crates: ## Verify that every crates.io workspace crate is in the release list.
	@$(SCRIPT_BASH) scripts/publish-crates.sh --check

check-version: ## Validate the workspace version metadata.
	@cargo xtask check-version

check-wasm: ## Validate the WebAssembly target compatibility of the workspace.
	@cargo check -p acorn-diff --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-core --no-default-features --features core --target wasm32-unknown-unknown
	@cargo check -p acorn-core --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-schema --no-default-features --features core --target wasm32-unknown-unknown
	@cargo check -p acorn-schema --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-schema --no-default-features --features wasm --target wasm32-unknown-unknown
	@cargo check -p acorn-acre --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-acre --no-default-features --features alloc,ron --target wasm32-unknown-unknown
	@cargo check -p acorn-assistant --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-export --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-sdk --features assets --target wasm32-unknown-unknown
	@cargo check -p acorn-analysis --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-service --no-default-features --features alloc --target wasm32-unknown-unknown
	@cargo check -p acorn-lib --no-default-features --features wasm --target wasm32-unknown-unknown
	@cargo check -p acorn-wasm --target wasm32-unknown-unknown

ci-retry: ## Retry a GitLab CI job, selecting interactively unless CI_JOB is set.
	@glab ci retry $(if $(CI_JOB),"$(CI_JOB)") $(if $(CI_PIPELINE),--pipeline-id "$(CI_PIPELINE)",$(if $(CI_REF),--branch "$(CI_REF)"))

ci-watch: ## Watch the latest GitLab CI pipeline for CI_REF or the current branch.
	@glab ci status $(if $(CI_REF),--branch "$(CI_REF)") --live

clean: ## Remove build artifacts and generated binaries.
	@cargo clean
	@$(CLEAN_BIN_CMD)

cli-starter: ## Write the skill's CLI starter guide from tests/cli-starter.
	@python3 scripts/build-cli-starter.py

cli-starter-check: ## Check that the CLI starter guide matches its app, and that the app passes the guide's quality gates.
	@python3 -m unittest discover -s scripts/tests -p 'test_build_cli_starter.py'
	@python3 scripts/build-cli-starter.py --check
	@cp Cargo.lock tests/cli-starter/Cargo.lock
	@cd tests/cli-starter && cargo fmt --check
	@cd tests/cli-starter && cargo clippy --all-targets -- -D warnings
	@cd tests/cli-starter && cargo test

completions: ## Regenerate checked-in ACORN shell completion files.
	@mkdir -p completions
	@cargo run --quiet --bin acorn -- --show-completions bash > completions/acorn.bash
	@cargo run --quiet --bin acorn -- --show-completions fish > completions/acorn.fish
	@cargo run --quiet --bin acorn -- --show-completions powershell > completions/_acorn.ps1
	@cargo run --quiet --bin acorn -- --show-completions zsh > completions/_acorn

cover: ## Run coverage analysis of product crates with tarpaulin, reusing instrumented build artifacts.
	@cargo build --package acorn-cli --bin acorn --profile coverage
	@CARGO_BIN_EXE_acorn="$(COVER_TEST_BIN)" cargo tarpaulin $(COVER_JOBS) $(COVER_ARGS) $(COVER_SCOPE)

cover-all: ## Run coverage analysis of every workspace member, including xtask and test fixtures.
	@cargo build --package acorn-cli --bin acorn --profile coverage
	@CARGO_BIN_EXE_acorn="$(COVER_TEST_BIN)" cargo tarpaulin $(COVER_JOBS) $(COVER_ARGS)

cover-clean: ## Run coverage analysis from a clean instrumented build (tarpaulin --force-clean).
	@cargo build --package acorn-cli --bin acorn --profile coverage
	@CARGO_BIN_EXE_acorn="$(COVER_TEST_BIN)" cargo tarpaulin $(COVER_JOBS) $(COVER_ARGS) $(COVER_SCOPE) --force-clean

cover-cli: ## Run scoped coverage analysis for acorn-cli.
	@cargo tarpaulin $(COVER_JOBS) -p acorn-cli $(COVER_ARGS)

cover-lib: ## Run scoped coverage analysis for acorn-lib.
	@cargo tarpaulin $(COVER_JOBS) -p acorn-lib $(COVER_ARGS)

deck-design: ## Watch slide templates and themes, and show each sample slide now beside how it was (DECKS=pattern THEME=name|all SIZE=1280x720 PORT=8790).
	@node crates/acorn-web/scripts/deck-design.mjs $(DECK_DESIGN_ARGS)

deck-design-once: ## Do one round of deck-design, picture each deck in target/deck-design, and fail on slide problems (KEEP=1 takes these slides as the ones to compare with).
	@node crates/acorn-web/scripts/deck-design.mjs --once $(if $(KEEP),--keep) $(DECK_DESIGN_ARGS)

deck-test: ## Render sample RevealJS decks and check every slide in Chromium, Firefox and WebKit (install their Playwright browsers first).
	@cargo run -p acorn-export --features embed --example render_deck -- target/decks
	@node crates/acorn-web/scripts/deck-smoke.mjs target/decks

design-check: ## Check that the design-system package matches the workspace and its version (no browser needed).
	@node crates/acorn-web/design-system/build.mjs --check
	@node crates/acorn-web/design-system/scripts/check-drift.mjs

design-package: design-check ## Build the design-system archive, OCI layout and checksums in target/design-system (nothing is uploaded).
	@npm --prefix crates/acorn-web/design-system/storybook ci --ignore-scripts
	@npm --prefix crates/acorn-web/design-system/storybook run build -- --output-dir "$(CURDIR)/target/design-system-storybook"
	@node crates/acorn-web/design-system/scripts/package.mjs --storybook target/design-system-storybook

design-package-check: ## Verify the design-system distributions and a clean install (add DIOXUS_CHECK=1 to build the Dioxus consumer).
	@node crates/acorn-web/design-system/scripts/check-package.mjs --storybook target/design-system-storybook $(if $(filter 1,$(DIOXUS_CHECK)),--with-dioxus)

design-preview: ## Serve and open the browser component catalog.
	@python3 crates/acorn-web/scripts/preview.py crates/acorn-web --port $(DESIGN_SYSTEM_PORT) --path /design-system/ --open

desktop-bot-test: ## Check Bot observation with loopback SSE and fixture credentials in Chromium and WebKit.
	@node --test crates/acorn-web/assets/remote.bot.test.mjs
	@node crates/acorn-web/scripts/bot-smoke.mjs "$(WEB_PUBLIC)" chromium
	@node crates/acorn-web/scripts/bot-smoke.mjs "$(WEB_PUBLIC)" webkit

desktop-build: ## Build the native application with the shared release frontend.
	@cd crates/acorn-desktop && cargo tauri build --config tauri.bundle.conf.json --no-bundle

desktop-check: ## Check the native Tauri shell (requires platform webview development libraries).
	@python3 crates/acorn-web/scripts/rust.py cargo check -p acorn-desktop --locked

desktop-companion: ## Stage the version-matched fixed native companion.
	@python3 crates/acorn-web/scripts/rust.py cargo build --bin acorn --features exec --locked
	@python3 crates/acorn-web/scripts/rust.py cargo build --bin acornd --locked
	@python3 crates/acorn-desktop/stage-companion.py

desktop-dev: desktop-companion ## Start the native shell after the shared frontend payload is ready.
	@$(MAKE) web-dev WEB_DESKTOP=1

desktop-dev-test: ## Test development readiness, launch ordering and watcher cleanup.
	@python3 -m unittest discover -s scripts/tests -p 'test_web_dev.py'

desktop-package-dev: ## Rebuild and archive the macOS development app with evidence and checksums.
	@python3 crates/acorn-desktop/release/manual.py --profile debug

desktop-package-manual: ## Build optimized, ad-hoc signed macOS manual-download artifacts; no notarization.
	@python3 crates/acorn-desktop/release/manual.py --profile release

desktop-preview-brew-check: ## Add the published preview tap, load the cask and verify its download without installing the app.
	@brew tap metascience/acorn https://code.ornl.gov/metascience/homebrew-acorn.git
	@git -C "$$(brew --repository metascience/acorn)" pull --ff-only
	@brew info --json=v2 --cask metascience/acorn/acorn-desktop-preview
	@brew fetch --cask metascience/acorn/acorn-desktop-preview

desktop-preview-cask: ## Generate a Homebrew preview cask for a publicly verified manual package.
	@test -n "$(DESKTOP_RELEASE_DIR)"
	@python3 crates/acorn-desktop/release/preview-cask.py "$(DESKTOP_RELEASE_DIR)"

desktop-preview-cask-check: desktop-preview-cask ## Check the generated cask with Homebrew style.
	@brew style "$(DESKTOP_RELEASE_DIR)/acorn-desktop-preview.rb"

desktop-publish-manual: ## Publish the manual package directory to ACORN GitLab previews using the existing glab login.
	@test -n "$(DESKTOP_RELEASE_DIR)"
	@python3 crates/acorn-desktop/release/publish-manual.py "$(DESKTOP_RELEASE_DIR)"

desktop-publish-preview-cask: ## Publish only the preview cask to the existing ACORN tap; requires glab login.
	@test -n "$(DESKTOP_RELEASE_DIR)"
	@python3 crates/acorn-desktop/release/preview-cask.py "$(DESKTOP_RELEASE_DIR)" --publish

desktop-release-candidate: ## Build the clean tagged native release candidate (macOS requires Developer ID/notarization).
	@python3 crates/acorn-desktop/release/build.py

desktop-release-publish: ## Publish accepted immutable artifacts and verify anonymous downloads; requires CI_JOB_TOKEN.
	@test -n "$(DESKTOP_RELEASE_CATALOG)" && test -n "$(DESKTOP_RELEASE_DIR)"
	@cargo xtask publish-desktop "$(DESKTOP_RELEASE_CATALOG)" "$(DESKTOP_RELEASE_DIR)"

desktop-release-review: ## Review accepted desktop artifacts offline; set DESKTOP_RELEASE_CATALOG and DESKTOP_RELEASE_DIR.
	@test -n "$(DESKTOP_RELEASE_CATALOG)" && test -n "$(DESKTOP_RELEASE_DIR)"
	@cargo xtask review-desktop "$(DESKTOP_RELEASE_CATALOG)" "$(DESKTOP_RELEASE_DIR)"

desktop-release-tools-test: ## Test release packaging and publication safeguards without publishing.
	@python3 -m unittest discover -s crates/acorn-desktop/release -p 'test_*.py'

desktop-save-diagnostics: ## Capture macOS version and recent native Save logs after the documented manual probe.
	@mkdir -p target/desktop-validation/save-diagnostics
	@sw_vers > target/desktop-validation/save-diagnostics/system.txt
	@/usr/bin/log show --last 5m --style compact --predicate 'process == "acorn-desktop" OR process == "TextEdit" OR subsystem == "com.apple.synapse"' > target/desktop-validation/save-diagnostics/events.log

desktop-service-test: ## Test native daemon installation guards without changing services.
	@python3 crates/acorn-web/scripts/rust.py cargo test -p acorn-desktop --locked --offline commands::daemon::tests

desktop-signing-status: ## List available macOS code-signing identities without revealing private keys.
	@security find-identity -v -p codesigning

desktop-ui-test: ## Check Desktop/Bot tabs and export workflows in Chromium and WebKit against WEB_PUBLIC.
	@python3 scripts/package-skills.py --output "$(WEB_PUBLIC)/skills"
	@cargo build --bin acorn
	@node crates/acorn-web/scripts/desktop-chat-smoke.mjs "$(WEB_PUBLIC)" chromium
	@node crates/acorn-web/scripts/desktop-chat-smoke.mjs "$(WEB_PUBLIC)" webkit
	@node crates/acorn-web/scripts/desktop-assistant-smoke.mjs "$(WEB_PUBLIC)" chromium
	@node crates/acorn-web/scripts/desktop-assistant-smoke.mjs "$(WEB_PUBLIC)" webkit
	@node crates/acorn-web/scripts/oakley-actions-smoke.mjs "$(WEB_PUBLIC)"
	@node crates/acorn-web/scripts/oakley-fixes-smoke.mjs "$(WEB_PUBLIC)"
	@node crates/acorn-web/scripts/oakley-window-smoke.mjs "$(WEB_PUBLIC)"

doc: ## Build the Rust documentation for the workspace.
	@cargo clean --doc
	@cargo doc --no-deps --all-features

doctest: ## Run the project doctests.
	@cargo test --doc

formal: ## Check the Lean proofs of the planning state machine (needs elan; the toolchain is pinned in lean/lean-toolchain).
	@cd .agents/skills/planning/lean && lean Skill.lean

fuzz: ## Run the configured fuzz target.
	@cargo +nightly fuzz run --fuzz-dir fuzz $(FUZZ_TARGET) $(FUZZ_ARGS)

fuzz-repro: ## Reproduce a specific fuzz crash from an artifact path.
	@test -n "$(FUZZ_CRASH)" || (echo "Set FUZZ_CRASH to an artifact file path" && exit 1)
	@cargo +nightly fuzz run --fuzz-dir fuzz $(FUZZ_TARGET) $(FUZZ_CRASH)

fuzz-smoke: ## Run lightweight fuzz smoke checks for the project.
	@rm -rf fuzz/artifacts
	@sh -c 'if command -v timeout >/dev/null 2>&1; then timeout --foreground --kill-after=30 180 cargo +nightly fuzz run --fuzz-dir fuzz diff fuzz/corpus/diff -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; else cargo +nightly fuzz run --fuzz-dir fuzz diff fuzz/corpus/diff -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; fi'
	@sh -c 'if command -v timeout >/dev/null 2>&1; then timeout --foreground --kill-after=30 180 cargo +nightly fuzz run --fuzz-dir fuzz location_repository fuzz/corpus/location_repository -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; else cargo +nightly fuzz run --fuzz-dir fuzz location_repository fuzz/corpus/location_repository -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; fi'
	@sh -c 'if command -v timeout >/dev/null 2>&1; then timeout --foreground --kill-after=30 180 cargo +nightly fuzz run --fuzz-dir fuzz powerpoint fuzz/corpus/powerpoint -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; else cargo +nightly fuzz run --fuzz-dir fuzz powerpoint fuzz/corpus/powerpoint -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; fi'
	@sh -c 'if command -v timeout >/dev/null 2>&1; then timeout --foreground --kill-after=30 180 cargo +nightly fuzz run --fuzz-dir fuzz rads fuzz/corpus/research_activity -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; else cargo +nightly fuzz run --fuzz-dir fuzz rads fuzz/corpus/research_activity -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; fi'
	@sh -c 'if command -v timeout >/dev/null 2>&1; then timeout --foreground --kill-after=30 180 cargo +nightly fuzz run --fuzz-dir fuzz toml_value fuzz/corpus/toml_value -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; else cargo +nightly fuzz run --fuzz-dir fuzz toml_value fuzz/corpus/toml_value -- -max_total_time=5 -rss_limit_mb=2048 -timeout=5 -print_final_stats=1; fi'

help: ## Show the available development tasks.
	@awk 'BEGIN {FS = ":.*## "; printf "Usage: make <target> [VERSION=x.y.z] [AGENT=opencode|codex|claude|copilot] [BENCH_ARGS=\"...\"] [BENCH_BASELINE=x.y.z] [BENCH_HISTORY=...] [CI_JOB=<id|name>] [CI_PIPELINE=<id>] [CI_REF=<branch|tag>] [REF=<branch|tag>] [TAG=vX.Y.Z] [WASM_PACK_BUILD_ARGS=\"...\"] [FUZZ_CRASH=path]\n\nTargets:\n"} /^[a-zA-Z0-9_-]+:.*## / {printf "  %-22s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

help-cli: ## Regenerate the ACORN CLI markdown help reference.
	@cargo run --bin acorn -- --markdown-help | awk 'length($$0) > 0 { while (blank > 0) { print ""; blank-- } print; next } { blank++ }' > CommandLineHelp.md
	@printf "Updated CommandLineHelp.md with the current ACORN CLI help.\n"

homebrew-formula: ## Generate the Homebrew formula for the CLI.
	@./scripts/homebrew/generate-formula.sh $(VERSION) ./Formula/acorn-cli.rb

images-publish-manifests: ## Publish all AMD64 and ARM64 release manifests.
	@docker buildx imagetools create --tag $(REGISTRY)/acorn/runner:$(VERSION) --tag $(REGISTRY)/acorn/runner:latest $(ACORN_IMAGE_AMD64) $(ACORN_IMAGE_ARM64)
	@docker buildx imagetools create --tag jhwohlgemuth/acorn:$(VERSION) --tag jhwohlgemuth/acorn:latest $(ACORN_DOCKER_AMD64) $(ACORN_DOCKER_ARM64)
	@docker buildx imagetools create --tag ghcr.io/jhwohlgemuth/acorn:$(VERSION) --tag ghcr.io/jhwohlgemuth/acorn:latest $(ACORN_GHCR_AMD64) $(ACORN_GHCR_ARM64)
	@docker buildx imagetools create --tag $(REGISTRY)/bucket/runner:$(VERSION) --tag $(REGISTRY)/bucket/runner:latest $(BUCKET_IMAGE_AMD64) $(BUCKET_IMAGE_ARM64)
	@docker buildx imagetools create --tag jhwohlgemuth/bucket:$(VERSION) --tag jhwohlgemuth/bucket:latest $(BUCKET_DOCKER_AMD64) $(BUCKET_DOCKER_ARM64)
	@docker buildx imagetools create --tag ghcr.io/jhwohlgemuth/bucket:$(VERSION) --tag ghcr.io/jhwohlgemuth/bucket:latest $(BUCKET_GHCR_AMD64) $(BUCKET_GHCR_ARM64)
	@docker buildx imagetools create --tag $(REGISTRY)/acorn/rust:$(VERSION) --tag $(REGISTRY)/acorn/rust:latest $(RUST_IMAGE_AMD64) $(RUST_IMAGE_ARM64)
	@docker buildx imagetools create --tag $(RUST_IMAGE_GHCR_VERSION) --tag $(RUST_IMAGE_GHCR_LATEST) $(RUST_IMAGE_GHCR_AMD64) $(RUST_IMAGE_GHCR_ARM64)

images-push-amd64: acorn-push-amd64 bucket-push-amd64 rust-push-amd64 ## Push all AMD64 release images from their native builder.

images-push-arm64: acorn-push-arm64 bucket-push-arm64 rust-push-arm64 ## Push all ARM64 release images from their native builder.

lint: protolint pslint shellcheck sqlcheck yamllint ## Format and lint the entire workspace.
	@cargo fmt --all
	@cargo clippy --fix --allow-dirty --workspace --no-deps --all-features --all-targets -- -D warnings

linux-package-amd64: build-linux-amd64 ## Build the AMD64 AppImage and Debian release packages.
	@sh scripts/package-linux.sh $(VERSION) $(DEFAULT_TARGET) amd64 x86_64

linux-package-arm64: build-linux-arm64 ## Build the ARM64 AppImage and Debian release packages.
	@sh scripts/package-linux.sh $(VERSION) $(DEFAULT_ARM64_TARGET) arm64 aarch64

linux-packages: linux-package-amd64 linux-package-arm64 ## Build AMD64 and ARM64 AppImage and Debian release packages.

mcpb: ## Build the MCP bundle artifacts for release packaging.
	@./bin/acorn-v$(VERSION) create mcp --binary ./bin/acorn-v$(VERSION) --platform linux --output ./bin/acorn-v$(VERSION)-x86_64-unknown-linux-musl.mcpb --clobber
	@./bin/acorn-v$(VERSION) create mcp --binary ./bin/acorn-v$(VERSION).exe --platform win32 --output ./bin/acorn-v$(VERSION)-x86_64-pc-windows-gnu.mcpb --clobber
	@$(call WRITE_SHA256,./bin/acorn-v$(VERSION)-x86_64-unknown-linux-musl.mcpb)
	@$(call WRITE_SHA256,./bin/acorn-v$(VERSION)-x86_64-pc-windows-gnu.mcpb)

oakley-preview: ## Serve and open the Oakley agent avatar design preview.
	@python3 crates/acorn-web/scripts/preview.py crates/acorn-web --port $(DESIGN_SYSTEM_PORT) --path /design-system/oakley/ --open

ontology: ontology-check ontology-test ontology-validate ontology-migrate ## Run all RADS v1 ontology checks.

ontology-check: ## Check RADS v1 metadata and the OWL 2 RL profile.
	@uv run --locked --script scripts/qa/ontology.py check

ontology-evaluate: ## Compare three offline Ontology Anything extraction modes on local fixtures.
	@uv run --offline --locked --script scripts/qa/ontology.py evaluate

ontology-migrate: ## Test all 66 RADS v1 vocabulary mappings in memory.
	@uv run --locked --script scripts/qa/ontology.py migrate

ontology-projection: ## Materialize and validate the Rust example with the reference tools.
	@uv run --locked --script scripts/qa/ontology.py projection

ontology-test: ## Test expected and forbidden RADS inferences.
	@uv run --locked --script scripts/qa/ontology.py test

ontology-validate: ## Validate inferred RADS data and negative cases with SHACL.
	@uv run --locked --script scripts/qa/ontology.py validate

ontology-view: ## Show RADS classes, fields and chains with inverse pairs collapsed.
	@uv run --locked --script scripts/qa/ontology.py view

plan-rubric-test: ## Run the planning PLN rubric: ast-grep rule tests, Python rule cases, the state-machine model check and the .wiki validator.
	@python3 -m unittest discover -s .agents/skills/planning/scripts -p 'test_*.py'
	@python3 .agents/skills/planning/scripts/state_machine.py
	@python3 .agents/skills/planning/scripts/validate_wiki.py .

protolint: ## Lint protobuf definitions with buf.
	@command -v buf >/dev/null 2>&1 || (echo "buf not found; install it from https://buf.build/docs/cli/installation/" >&2; exit 1)
	@buf lint

pslint: ## Lint PowerShell scripts and check their formatting with PSScriptAnalyzer.
	@if command -v pwsh >/dev/null 2>&1; then \
		pwsh -NoLogo -NoProfile -NonInteractive -File scripts/lint-powershell.ps1; \
	else echo "pwsh not found, skipping"; fi

publish-site: ## Publish the site that `make site` built to acorn.ornl.gov.
	@test -f $(SITE)/index.html || { echo "Build the site first with make site" >&2; exit 1; }
	@rm -rf target/site-repository
	@git clone --depth 1 "https://user:${ACCESS_TOKEN}@code-int.ornl.gov/sites/acorn.git" target/site-repository
	@rm -rf target/site-repository/html
	@cp -R $(SITE) target/site-repository/html
	@cd target/site-repository && git add html && (git diff --cached --quiet || (git commit -m "Publish ACORN site" && git push))

release-checksums: ## Generate SHA256 checksums for release artifacts.
	@$(call WRITE_SHA256,./bin/acorn-v$(VERSION))
	@$(call WRITE_SHA256,./bin/acorn-v$(VERSION).exe)

release-download: ## Download TAG release assets into the release-artifacts directory.
	@glab release download "$(TAG)" --dir release-artifacts

release-list: ## List recent GitLab releases.
	@glab release list --per-page 10

release-retry: ## Retry a job in the latest REF pipeline.
	@$(MAKE) ci-retry CI_JOB="$(CI_JOB)" CI_PIPELINE="$(CI_PIPELINE)" CI_REF="$(REF)"

release-version: check-release-apps ## Check application coverage, bump the shared release version and verify it.
	@cargo xtask release-version $(VERSION)
	@$(MAKE) cli-starter
	@$(MAKE) check-release-crates check-version

release-view: ## Show the GitLab release and assets for TAG.
	@glab release view "$(TAG)"

release-watch: ## Watch the latest REF pipeline used to publish a release.
	@$(MAKE) ci-watch CI_REF="$(REF)"

rubric-baseline: ## Compare Praxis ast-grep findings in crates/ with the per-rule legacy baseline.
	@python3 .agents/skills/praxis/scripts/rubric.py baseline

rubric-check: ## Report Praxis ast-grep findings on Rust lines changed against RUBRIC_BASE (default main).
	@python3 .agents/skills/praxis/scripts/rubric.py changed --base $(or $(RUBRIC_BASE),main)

rubric-list: ## List every Praxis ast-grep finding in RUBRIC_PATHS (default crates/), changed or not.
	@python3 .agents/skills/praxis/scripts/rubric.py list $(RUBRIC_PATHS)

rubric-test: ## Run Praxis ast-grep rule tests, fixture expectations and catalog linkage.
	@python3 .agents/skills/praxis/scripts/rubric.py test

rust-clean: ## Remove Rust toolchain Docker images from the local registry.
	@docker rmi -f $(REGISTRY)/acorn/rust:$(VERSION)
	@docker rmi -f $(RUST_IMAGE_AMD64)
	@docker rmi -f $(RUST_IMAGE_ARM64)
	@docker rmi -f $(REGISTRY)/acorn/rust:latest

rust-image: rust-image-amd64 rust-image-arm64 ## Build the Rust toolchain images used for CI and container builds.

rust-image-amd64: ## Build the AMD64 Rust toolchain image on its native builder.
	@docker --context $(RUST_AMD64_CONTEXT) build $(IMAGE_BUILD_CACHE) --platform linux/amd64 --build-arg DOCKER_HUB_REGISTRY=$(DOCKER_HUB_REGISTRY) --build-arg RUST_VERSION=$(RUST_VERSION) -t $(RUST_IMAGE_AMD64) -t $(RUST_IMAGE_GHCR_AMD64) -f Dockerfile.rust .

rust-image-arm64: ## Build the ARM64 Rust toolchain image on its native builder.
	@docker --context $(RUST_ARM64_CONTEXT) build $(IMAGE_BUILD_CACHE) --platform linux/arm64 --build-arg DOCKER_HUB_REGISTRY=$(DOCKER_HUB_REGISTRY) --build-arg RUST_VERSION=$(RUST_VERSION) -t $(RUST_IMAGE_ARM64) -t $(RUST_IMAGE_GHCR_ARM64) -f Dockerfile.rust .

rust-publish-ghcr: rust-image ## Build and publish the multi-platform Rust toolchain image to GitHub Container Registry.
	@$(MAKE) rust-push-ghcr

rust-push: rust-push-savannah rust-push-ghcr ## Push the Rust toolchain images to all configured registries.

rust-push-amd64: ## Push AMD64 Rust image tags.
	@docker --context $(RUST_AMD64_CONTEXT) push $(RUST_IMAGE_AMD64)
	@docker --context $(RUST_AMD64_CONTEXT) push $(RUST_IMAGE_GHCR_AMD64)

rust-push-arm64: ## Push ARM64 Rust image tags.
	@docker --context $(RUST_ARM64_CONTEXT) push $(RUST_IMAGE_ARM64)
	@docker --context $(RUST_ARM64_CONTEXT) push $(RUST_IMAGE_GHCR_ARM64)

rust-push-ghcr: ## Push Rust toolchain images to GitHub Container Registry.
	@docker --context $(RUST_AMD64_CONTEXT) push $(RUST_IMAGE_GHCR_AMD64)
	@docker --context $(RUST_ARM64_CONTEXT) push $(RUST_IMAGE_GHCR_ARM64)
	@docker buildx imagetools create --tag $(RUST_IMAGE_GHCR_VERSION) --tag $(RUST_IMAGE_GHCR_LATEST) $(RUST_IMAGE_GHCR_AMD64) $(RUST_IMAGE_GHCR_ARM64)

rust-push-savannah: ## Push Rust toolchain images to the Savannah registry.
	@docker --context $(RUST_AMD64_CONTEXT) push $(RUST_IMAGE_AMD64)
	@docker --context $(RUST_ARM64_CONTEXT) push $(RUST_IMAGE_ARM64)
	@docker buildx imagetools create --tag $(REGISTRY)/acorn/rust:$(VERSION) --tag $(REGISTRY)/acorn/rust:latest $(RUST_IMAGE_AMD64) $(RUST_IMAGE_ARM64)

rust-version: ## Print the Rust toolchain version string.
	@echo $(RUST_VERSION)

setup: ## Install the Rust toolchain and project development dependencies.
	@rustup update stable
	@cargo install $(DEV_DEPENDENCIES) --locked
	@rustup target add $(TARGETS)

shellcheck: ## Run shellcheck across the project scripts.
	@if command -v shellcheck >/dev/null 2>&1; then \
		for file in $$(find scripts -type f -name '*.sh'); do tr -d '\r' < "$$file" > "$$file.tmp" && mv "$$file.tmp" "$$file"; done; \
		find scripts -type f -name '*.sh' -print0 | sort -z | xargs -0 shellcheck; \
	else echo "shellcheck not found, skipping"; fi

skill-check: ## Check one skill: make skill-check SKILL=praxis.
	@python3 scripts/skills-eval.py check --skill $(SKILL) --waza $(WAZA)

skill-test: ## Run one skill's offline suite: make skill-test SKILL=planning.
	@python3 scripts/skills-eval.py test --skill $(SKILL) --waza $(WAZA)

skill-test-real: ## Opt-in model runs: SKILL=name WAZA_MODEL=model-id.
	@python3 scripts/skills-eval.py real --skill $(SKILL) --model $(WAZA_MODEL) --waza $(WAZA)

skills-check: ## Check every declared skill and Waza spec without model calls.
	@python3 scripts/skills-eval.py check --waza $(WAZA)

skills-dev: ## Open the interactive Waza loop for SKILL.
	@python3 scripts/skills-eval.py dev --skill $(SKILL) --waza $(WAZA)

skills-test: ## Run offline graders, mock harness and rule suite for every skill.
	@python3 scripts/skills-eval.py test --waza $(WAZA)

site: ## Build acorn.ornl.gov: the workspace at the root, the book in docs and the design system in design.
	@MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" $(MAKE) web-pages WEB_BASE_PATH=/
	@node crates/acorn-web/scripts/site.mjs $(WEB_PUBLIC) $(SITE)

site-test: ## Smoke-test the built site with Chromium behind a server without an application fallback (run site first).
	@node crates/acorn-web/scripts/site-smoke.mjs $(SITE)

sqlcheck: ## Run SQL linting and formatting for migrations.
	@if command -v sqruff >/dev/null 2>&1; then \
		sqruff fix crates/acorn-lib/assets/migrations && sqruff lint crates/acorn-lib/assets/migrations; \
	else echo "sqruff not found, skipping"; fi

storybook: ## Start the component Storybook and Oakley playground on port 6006.
	@npm --prefix crates/acorn-web/design-system/storybook run dev

storybook-build: ## Build Storybook and Oakley into the Pages artifact's design directory.
	@npm --prefix crates/acorn-web/design-system/storybook ci --ignore-scripts
	@npm --prefix crates/acorn-web/design-system/storybook run build -- --output-dir "$(CURDIR)/$(WEB_PUBLIC)/design"

storybook-test: ## Test the published Storybook at WEB_BASE_PATH/design with Chromium.
	@MSYS2_ENV_CONV_EXCL="ACORN_STORYBOOK_BASE" ACORN_STORYBOOK_ROOT="$(CURDIR)/$(WEB_PUBLIC)/design" ACORN_STORYBOOK_BASE="$(WEB_BASE_PATH)/design" npm --prefix crates/acorn-web/design-system/storybook test

test: ## Run the main test suite with nextest.
	@CARGO_BIN_EXE_acorn="$(CLI_TEST_BIN)" cargo nextest run

test-acp: ## Run interoperability tests for AGENT=opencode|codex|claude|copilot.
	@case "$(AGENT)" in claude|codex|copilot|opencode) ;; *) echo "Unsupported AGENT '$(AGENT)'; expected claude, codex, copilot, or opencode"; exit 2;; esac
	@if [ "$(AGENT)" = codex ] && ! command -v codex-acp >/dev/null 2>&1; then \
		echo "codex-acp is required for AGENT=codex but was not found on PATH."; \
		echo "Install it with: npm install -g @agentclientprotocol/codex-acp"; \
		echo "The global install does not require npx. If npm is unavailable, install Node.js/npm or download a standalone binary:"; \
		echo "https://github.com/agentclientprotocol/codex-acp/releases"; \
		exit 2; \
	fi
	@if [ "$(AGENT)" = claude ] && ! command -v claude-agent-acp >/dev/null 2>&1; then \
		echo "claude-agent-acp is required for AGENT=claude but was not found on PATH."; \
		echo "Install it with: npm install -g @agentclientprotocol/claude-agent-acp"; \
		echo "Authenticate with: claude auth login"; \
		exit 2; \
	fi
	@ACORN_TEST_ACP_AGENT="$(AGENT)" cargo nextest run -p acorn-lib --test acp_interoperability --no-default-features --features acp,analysis --run-ignored only --success-output final

test-all: ## Run the full suite including ignored tests.
	@CARGO_BIN_EXE_acorn="$(CLI_TEST_BIN)" cargo nextest run --run-ignored all

test-ci: lint ## Run the CI-style test workflow.
	@cargo build --package acorn-cli --bin acorn
	@CARGO_BIN_EXE_acorn="$(CLI_TEST_BIN)" XDG_CACHE_HOME=$(CURDIR)/.cache cargo test --lib --bins --tests
	@cargo build --package acorn-cli --bin acorn --no-default-features
	@CARGO_BIN_EXE_acorn="$(CLI_TEST_BIN)" XDG_CACHE_HOME=$(CURDIR)/.cache cargo test --lib --bins --tests --no-default-features

test-export-pdf: ## Check direct/native PDF rendering and rejection of broken images (requires Chromium and pdfimages).
	@python3 crates/acorn-web/scripts/rust.py cargo nextest run -p acorn-cli --bin acorn --test registry --locked --offline --run-ignored all -E 'test(test_direct_and_shared_pdf_renderers_create_valid_artifacts) | test(test_direct_and_shared_updates_pdf_render) | test(test_export_pdf_rejects_unavailable_images_before_replacing_output)'

test-ollama: ## Run configured Ollama interoperability tests.
	@test -n "$(TEST_OLLAMA_MODEL)" || (echo "TEST_OLLAMA_MODEL must be set in .env or the make environment"; exit 2)
	@ACORN_TEST_OLLAMA=1 ACORN_TEST_OLLAMA_BASE_URL="$(TEST_OLLAMA_BASE_URL)" ACORN_TEST_OLLAMA_MODEL="$(TEST_OLLAMA_MODEL)" cargo nextest run -p acorn-lib --test ollama_interoperability --no-default-features --features analysis --run-ignored only --success-output final

test-openai: ## Run configured OpenAI-compatible interoperability tests.
	@test -n "$(TEST_OPENAI_BASE_URL)" || (echo "TEST_OPENAI_BASE_URL must be set in .env or the make environment"; exit 2)
	@test -n "$(TEST_OPENAI_MODEL)" || (echo "TEST_OPENAI_MODEL must be set in .env or the make environment"; exit 2)
	@ACORN_TEST_OPENAI_COMPATIBLE=1 ACORN_TEST_OPENAI_BASE_URL="$(TEST_OPENAI_BASE_URL)" ACORN_TEST_OPENAI_MODEL="$(TEST_OPENAI_MODEL)" OPENAI_API_KEY="$(TEST_OPENAI_API_KEY)" cargo nextest run -p acorn-lib --test openai_interoperability --no-default-features --features analysis --run-ignored only --success-output final

test-quick: ## Run the test suite without the SLOW_TESTS gate (inner loop; run make test-slow or make test before pushing).
	@CARGO_BIN_EXE_acorn="$(CLI_TEST_BIN)" cargo nextest run -E 'not ($(SLOW_TESTS))'

test-slow: ## Run only the SLOW_TESTS gate that make test-quick skips.
	@CARGO_BIN_EXE_acorn="$(CLI_TEST_BIN)" cargo nextest run -E '$(SLOW_TESTS)'

test-webmcp: ## Run WebMCP adapter and browser lifecycle tests.
	@node --test crates/acorn-wasm/web/webmcp.test.mjs crates/acorn-web/assets/effects.test.mjs

test-webmcp-package: ## Verify the staged WebMCP package contents.
	@node -e 'const assert = require("node:assert/strict"); const fs = require("node:fs"); const path = require("node:path"); const root = "target/acorn-wasm/pkg"; const manifest = JSON.parse(fs.readFileSync(path.join(root, "package.json"), "utf8")); const required = ["acorn.d.ts", "acorn.js", "acorn_bg.wasm", "webmcp.d.ts", "webmcp.js"]; assert.equal(manifest.main, "acorn.js"); assert.equal(manifest.types, "acorn.d.ts"); assert.deepEqual(required.filter((file) => !manifest.files.includes(file)), []); required.forEach((file) => assert.ok(fs.existsSync(path.join(root, file)), `Missing package file: $${file}`));'

test-webmcp-workspace: ## Smoke-test WebMCP, simulated and native, against a built browser release (run web-pages first).
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/tests/webmcp-workspace.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"

version: ## Print the project version string.
	@echo $(VERSION)

web-bucket-test: ## Test repository refresh provenance, selections and bounded remote loading.
	@python3 crates/acorn-web/scripts/rust.py cargo test -p acorn-web --locked --offline --bin acorn-web buckets::
	@node --test crates/acorn-web/assets/remote.test.mjs

web-build: web-cli web-map web-prepare ## Build the release browser and verify its single WASM payload.
	@python3 crates/acorn-web/scripts/clean-output.py
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" python3 crates/acorn-web/scripts/rust.py "$(DIOXUS)" build --package acorn-web --platform web --release --profile web-release --debug-symbols false --base-path "$(WEB_BASE_PATH)" --locked
	@node crates/acorn-web/scripts/preload-wasm.mjs $(WEB_PUBLIC)
	@python3 scripts/package-skills.py --output $(WEB_PUBLIC)/skills
	@python3 scripts/package-skills.py --output $(WEB_PUBLIC)/skills --check
	@node crates/acorn-web/scripts/check-package.mjs $(WEB_PUBLIC)

web-check: design-check web-prepare ## Check browser Rust, WASM portability, formatting and lint.
	@python3 crates/acorn-web/scripts/rust.py cargo fmt -p acorn-web -- --check
	@python3 crates/acorn-web/scripts/rust.py cargo check -p acorn-web --target wasm32-unknown-unknown
	@python3 crates/acorn-web/scripts/rust.py cargo clippy -p acorn-web --all-targets -- -D warnings
	@python3 crates/acorn-web/scripts/rust.py cargo check -p acorn-web --features js-lint
	@python3 crates/acorn-web/scripts/rust.py cargo clippy -p acorn-web --target wasm32-unknown-unknown -- -D warnings

web-cli: ## Ensure the local Dioxus CLI exists, or validate an explicit override.
	@if [ "$(DIOXUS)" = "$(CURDIR)/target/tools/dioxus/bin/dx" ]; then case "$$("$(DIOXUS)" --version 2>/dev/null)" in "dioxus 0.7.10"*) ;; *) $(MAKE) web-setup ;; esac; fi
	@command -v "$(DIOXUS)" >/dev/null 2>&1 || { echo "Dioxus CLI not executable: $(DIOXUS). Check DIOXUS or run make web-setup." >&2; exit 1; }

web-theme-test: ## Check generated theme freshness, package discovery and visual comparison safeguards.
	@python3 crates/acorn-web/scripts/build-themes.py --check
	@python3 crates/acorn-web/scripts/test-build-themes.py
	@node --test crates/acorn-web/scripts/theme-visual.test.mjs

web-themes: ## Discover and validate local theme packages.
	@python3 crates/acorn-web/scripts/build-themes.py

web-deps: ## Install pinned browser frontend tooling.
	@for attempt in 1 2 3; do \
		npm --prefix crates/acorn-web ci --ignore-scripts && break; \
		test "$$attempt" -eq 3 && exit 1; \
		echo "web-deps: transient Windows file lock; retrying ($$attempt/3)" >&2; \
		sleep 2; \
	done

web-dev: web-stop web-cli web-map web-prepare ## Run coordinated Dioxus and map Fast Refresh servers (LAN for browser, loopback for desktop).
	@python3 crates/acorn-web/scripts/dev.py $(if $(filter 1,$(WEB_DESKTOP)),--native-shell) "$(DIOXUS)" serve --package acorn-web --platform web --addr $(WEB_DEV_HOST) --port $(WEB_PORT) --open false --interactive false

web-doctor: ## Diagnose browser development prerequisites without changing the machine.
	@python3 crates/acorn-web/scripts/doctor.py "$(DIOXUS)" --frontend-port $(WEB_PORT)

web-editor-bundle: web-lint ## Bundle the local CodeMirror editor and dependency license notices.
	@npm --prefix crates/acorn-web run build:editor

web-fix: web-deps ## Apply safe Oxlint fixes to authored JavaScript and TypeScript.
	@npm --prefix crates/acorn-web exec -- oxlint -c .oxlintrc.json --fix crates/acorn-export/assets/diagram.js crates/acorn-web crates/acorn-wasm/web crates/acorn-wasm/examples/webmcp docs

web-format: web-deps ## Format authored repository JavaScript and TypeScript with Oxfmt.
	@npm --prefix crates/acorn-web exec -- oxfmt --write crates/acorn-export/assets/diagram.js 'crates/acorn-web/**/*.{js,mjs,ts,tsx}' 'crates/acorn-wasm/web/**/*.{js,mjs,ts,tsx}' 'crates/acorn-wasm/examples/webmcp/**/*.{js,mjs,ts,tsx}' 'docs/**/*.{js,mjs,ts,tsx}' '!**/vendor/**' '!**/generated/**' '!**/dist/**' '!**/storybook-static/**' '!docs/mermaid.min.js'

web-lint: web-deps web-themes ## Lint all authored repository JavaScript, TypeScript and CSS.
	@npm --prefix crates/acorn-web exec -- oxlint -c .oxlintrc.json --deny-warnings crates/acorn-export/assets/diagram.js crates/acorn-web crates/acorn-wasm/web crates/acorn-wasm/examples/webmcp docs
	@npm --prefix crates/acorn-web exec -- stylelint --config crates/acorn-web/stylelint.config.mjs --max-warnings 0 --ignore-pattern '**/generated/**' --ignore-pattern '**/vendor/**' 'crates/acorn-cli/assets/styles/**/*.css' 'crates/acorn-web/assets/**/*.css' 'crates/acorn-web/themes/**/*.css' 'crates/acorn-web/design-system/**/*.css' 'crates/acorn-web/geospatial/src/**/*.css' 'docs/*.css'

web-map: web-lint ## Build and stage the pinned offline organization map.
	@for attempt in 1 2 3; do \
		npm --prefix crates/acorn-web/geospatial ci --ignore-scripts && break; \
		test "$$attempt" -eq 3 && exit 1; \
		echo "web-map: transient Windows file lock; retrying ($$attempt/3)" >&2; \
		sleep 3; \
	done
	@npm --prefix crates/acorn-web/geospatial run build
	@node crates/acorn-web/scripts/stage-map.mjs

web-package: web-build ## Package the browser release archive and SHA-256 sidecar.
	@cargo xtask package-web

web-pages: web-build ## Build static Pages assets, the design Storybook, the mdBook, and the SPA fallback.
	@$(MAKE) storybook-build
	@$(MAKE) book-pages
	@cp $(WEB_PUBLIC)/index.html $(WEB_PUBLIC)/404.html
	@touch $(WEB_PUBLIC)/.nojekyll

web-pages-check: web-stop ## Stop local web servers, then run the Pages publication check, build, and browser tests.
	@$(MAKE) check-release-apps
	@$(MAKE) design-check
	@MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" $(MAKE) web-pages WEB_BASE_PATH=/acorn
	@MSYS2_ARG_CONV_EXCL="WEB_BASE_PATH=" $(MAKE) web-test-pages WEB_BASE_PATH=/acorn

web-prepare: web-editor-bundle ## Stage canonical documentation artwork and the WebMCP adapter.
	@python3 crates/acorn-web/scripts/stage-assets.py

web-preview: ## Serve the built browser locally for review (run web-build first).
	@python3 crates/acorn-web/scripts/preview.py $(WEB_PUBLIC) --port $(WEB_PORT)

web-publish: check-release-apps ## Upload the existing browser archive to the GitLab package registry.
	@cargo xtask publish-web

web-setup: ## Install the pinned Dioxus CLI locally and the WASM target.
	@rustup target add wasm32-unknown-unknown
	@python3 crates/acorn-web/scripts/rust.py cargo install dioxus-cli --version 0.7.10 --locked --root target/tools/dioxus

web-skill: ## Stage and verify the release-matched skill catalog and the acorn-skill compatibility alias.
	@python3 scripts/package-skills.py
	@python3 scripts/package-skills.py --check
	@python3 scripts/package-acorn-skill.py --check

web-stop: ## Stop this checkout's web-dev and browser preview processes.
	@python3 crates/acorn-web/scripts/stop.py

web-test: web-prepare web-theme-test ## Test browser bounds, ten real WASM operations and WebMCP.
	@python3 -m unittest discover -s scripts/tests -p 'test_package_acorn_skill.py'
	@python3 -m unittest discover -s scripts/tests -p 'test_package_skills.py'
	@python3 -m unittest discover -s scripts/tests -p 'test_web_dev.py'
	@python3 -m unittest discover -s scripts/tests -p 'test_web_doctor.py'
	@python3 -m unittest discover -s scripts/tests -p 'test_web_stop.py'
	@python3 crates/acorn-web/scripts/rust.py cargo test -p acorn-web
	@$(MAKE) test-webmcp
	@node --test crates/acorn-web/scripts/acceptance.test.mjs crates/acorn-web/scripts/storage-keys.test.mjs crates/acorn-web/assets/dashboard-layout.test.mjs crates/acorn-web/assets/diagram.test.mjs crates/acorn-web/assets/graph-force.test.mjs crates/acorn-web/assets/remote.test.mjs crates/acorn-web/assets/scripts/ror-index-worker.test.mjs crates/acorn-web/assets/scripts/schedule-draft-banner.test.mjs crates/acorn-web/assets/syntax.test.mjs crates/acorn-web/assets/window-sync.test.mjs crates/acorn-web/assets/workspace-storage.test.mjs
	@npm --prefix crates/acorn-web/geospatial ci --ignore-scripts
	@npm --prefix crates/acorn-web/geospatial test
	@$(MAKE) web-test-wasm

web-test-engines: ## Smoke-test browser effects and page settings in Firefox and WebKit, Oakley's drawings in Firefox, and repository feedback and image storage in WebKit (install their Playwright browsers first).
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/cross-engine-smoke.mjs firefox "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/cross-engine-smoke.mjs webkit "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" ACORN_BROWSER_ENGINE=firefox node crates/acorn-web/scripts/page-settings-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" ACORN_BROWSER_ENGINE=webkit node crates/acorn-web/scripts/page-settings-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" ACORN_BROWSER_ENGINE=webkit node crates/acorn-web/scripts/repository-feedback-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/local-files-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)" webkit
	@ACORN_WEB_ENGINE=firefox node --test crates/acorn-web/scripts/design-system-oakley.test.mjs
	@ACORN_BROWSER_ENGINE=webkit node --test --test-name-pattern 'IndexedDB rejects Blobs' crates/acorn-web/scripts/workspace-storage-browser.test.mjs

web-test-pages: ## Smoke-test the built Pages site with Chromium (npm ci and playwright install first).
	@$(MAKE) storybook-test
	@npm --prefix crates/acorn-web run test:design-system
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/template-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/editor-app-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/tab-sync-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/pages-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/page-settings-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/buckets-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/graph-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/graph-sources-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/local-files-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" ACORN_BROWSER_ENGINE=chromium node crates/acorn-web/scripts/repository-feedback-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@$(MAKE) test-webmcp-workspace
	@MSYS2_ARG_CONV_EXCL="$(WEB_BASE_PATH)" node crates/acorn-web/scripts/presentation-smoke.mjs "$(WEB_PUBLIC)" "$(WEB_BASE_PATH)"
	@node crates/acorn-web/scripts/mermaid-smoke.mjs
	@node crates/acorn-web/scripts/syntax-smoke.mjs
	@node crates/acorn-web/scripts/editor-smoke.mjs
	@node --test crates/acorn-web/scripts/workspace-storage-browser.test.mjs

web-test-wasm: web-prepare ## Run all ten browser operations in the real WASM runtime.
	@python3 crates/acorn-web/scripts/rust.py wasm-pack test --node crates/acorn-web --lib --bin acorn-web

yamllint: ## Lint tracked and new YAML files with yamllint (configured in .yamllint.yaml).
	@if command -v yamllint >/dev/null 2>&1; then \
		git ls-files -co --exclude-standard -z '*.yml' '*.yaml' | xargs -0 yamllint --strict; \
	else echo "yamllint not found, skipping"; fi

ACORND_WINDOWS_TARGET = x86_64-pc-windows-msvc
ACORN_DOCKER_AMD64 = jhwohlgemuth/acorn:$(VERSION)-amd64
ACORN_DOCKER_ARM64 = jhwohlgemuth/acorn:$(VERSION)-arm64
ACORN_GHCR_AMD64 = ghcr.io/jhwohlgemuth/acorn:$(VERSION)-amd64
ACORN_GHCR_ARM64 = ghcr.io/jhwohlgemuth/acorn:$(VERSION)-arm64
ACORN_IMAGE_AMD64 = $(REGISTRY)/acorn/runner:$(VERSION)-amd64
ACORN_IMAGE_ARM64 = $(REGISTRY)/acorn/runner:$(VERSION)-arm64
AGENT ?= opencode
ARTIFACT_TARGET_DIR = $(if $(CARGO_TARGET_DIR),$(CARGO_TARGET_DIR),target)
BENCH_BASELINE = $(VERSION)
BENCH_HISTORY =
BENCH_OUTPUT = $(ARTIFACT_TARGET_DIR)/benchmark-results
BUCKET_DOCKER_AMD64 = jhwohlgemuth/bucket:$(VERSION)-amd64
BUCKET_DOCKER_ARM64 = jhwohlgemuth/bucket:$(VERSION)-arm64
BUCKET_GHCR_AMD64 = ghcr.io/jhwohlgemuth/bucket:$(VERSION)-amd64
BUCKET_GHCR_ARM64 = ghcr.io/jhwohlgemuth/bucket:$(VERSION)-arm64
BUCKET_IMAGE_AMD64 = $(REGISTRY)/bucket/runner:$(VERSION)-amd64
BUCKET_IMAGE_ARM64 = $(REGISTRY)/bucket/runner:$(VERSION)-arm64
CARGO_SHEAR_VERSION = 1.14.0
CI_JOB =
CI_PIPELINE =
CI_REF =
# acorn-cli unit tests run the CLI through assert_cmd, which needs this path: Cargo sets
# CARGO_BIN_EXE_acorn only for integration tests, and its newer build-dir layout defeats the fallback.
CLI_TEST_BIN = $(abspath $(ARTIFACT_TARGET_DIR))/debug/acorn$(if $(filter Windows_NT,$(OS)),.exe,)
# Shared tarpaulin flags. Default targets omit --force-clean so warm runs reuse instrumented artifacts; use cover-clean for a clean build.
# tarpaulin otherwise adds -Cdebuginfo=2 to every crate; llvm coverage maps lines without DWARF, and full DWARF overflowed 55 GB of disk.
COVER_ARGS = --out lcov --line --no-dead-code --engine llvm --profile coverage --locked --timeout 300 --rustflags=-Cdebuginfo=0
# Default coverage scope: product crates only. The maintenance tool and the downstream-host fixture run under make cover-all.
COVER_SCOPE = --workspace --exclude acorn-downstream-host-fixture --exclude xtask --exclude-files 'xtask/*' 'tests/downstream-host/*'
# tarpaulin --force-clean deletes the debug output folder, so coverage runs the CLI built under its own profile.
COVER_TEST_BIN = $(abspath $(ARTIFACT_TARGET_DIR))/coverage/acorn$(if $(filter Windows_NT,$(OS)),.exe,)
DEFAULT_ARM64_TARGET = aarch64-unknown-linux-musl
DECK_DESIGN_ARGS = $(if $(DECKS),--decks="$(DECKS)") $(if $(THEME),--theme="$(THEME)") $(if $(SIZE),--size="$(SIZE)") $(if $(PORT),--port="$(PORT)")
DEFAULT_TARGET = `awk -F ' = ' '$$1 ~ /default-target/ { gsub(/["\r]/, "", $$2); printf("%s",$$2) }' Cargo.toml | tr . _`
DEFAULT_WINDOWS_TARGET = x86_64-pc-windows-gnu
DEV_DEPENDENCIES = \
	cargo-audit \
	cargo-auditable \
	cargo-deb@3.8.0 \
	cargo-deny \
	cargo-fuzz \
	cargo-insta \
	cargo-msrv \
	cargo-nextest \
	cargo-shear@$(CARGO_SHEAR_VERSION) \
	cargo-tarpaulin \
	cargo-udeps \
	mdbook \
	mdbook-mermaid \
	mdbook-pikchr \
	sqruff \
	tauri-cli@2.13.0 \
	wasm-pack
# Use a dedicated Dioxus executable: some environments map `dx` to Deno.
DIOXUS ?= $(CURDIR)/target/tools/dioxus/bin/dx
DOCKER_HUB_REGISTRY = mirror.gcr.io/library
FUZZ_ARGS =
FUZZ_TARGET = rads
IMAGE_AMD64_CONTEXT ?= oklahoma
IMAGE_ARM64_CONTEXT ?= dante
IMAGE_BUILD_CACHE ?= --no-cache
MUSL_BUILD ?= cargo build
ORNL_HUB_PROXY = regproxy.ornl.gov/hub_proxy
PLATFORM = linux/amd64
REF ?= main
REGISTRY = savannah.ornl.gov/research-enablement
RUST_AMD64_CONTEXT ?= $(IMAGE_AMD64_CONTEXT)
RUST_ARM64_CONTEXT ?= $(IMAGE_ARM64_CONTEXT)
RUST_IMAGE_AMD64 = $(REGISTRY)/acorn/rust:$(VERSION)-amd64
RUST_IMAGE_ARM64 = $(REGISTRY)/acorn/rust:$(VERSION)-arm64
RUST_IMAGE_GHCR = ghcr.io/jhwohlgemuth/acorn
RUST_IMAGE_GHCR_AMD64 = $(RUST_IMAGE_GHCR):rust-$(VERSION)-amd64
RUST_IMAGE_GHCR_ARM64 = $(RUST_IMAGE_GHCR):rust-$(VERSION)-arm64
RUST_IMAGE_GHCR_LATEST = $(RUST_IMAGE_GHCR):rust-latest
RUST_IMAGE_GHCR_VERSION = $(RUST_IMAGE_GHCR):rust-$(VERSION)
RUST_VERSION = `awk -F ' = ' '$$1 ~ /rust-version/ { gsub(/["\r]/, "", $$2); printf("%s",$$2) }' Cargo.toml`
# Nextest filter for tests that took 3 s or more on the 4-vCPU cloud machine (COVT-03). make test-quick skips them; make test-slow runs only them; make test runs everything.
SLOW_TESTS = test(=command::tests::test_version_probe_timeout) \
	| test(=io::adapter::tests::laws::research_activity_normalization_is_idempotent) \
	| test(=io::mcp::tests::client::test_streamable_http_cancellation_during_catalog_pagination) \
	| test(=io::mcp::tests::client::test_streamable_http_cancellation_releases_request_and_client_is_reusable) \
	| test(=io::mcp::tools::tests::analysis::test_online_remote_source_uses_the_native_analysis_service) \
	| test(=test_untrusted_rejects_implicit_release) \
	| test(=vocabulary::tests::test_committed_resolution_fixtures) \
	| test(=vocabulary::tests::test_declared_terms_are_stable_when_entry_order_changes)
TAG ?= v$(VERSION)
TARGETS = \
	i586-unknown-linux-musl \
	i686-unknown-linux-gnu \
	aarch64-unknown-linux-musl \
	arm-unknown-linux-gnueabi \
	arm-unknown-linux-musleabi \
	riscv64gc-unknown-linux-gnu \
	x86_64-unknown-linux-gnu \
	x86_64-unknown-linux-musl \
	x86_64-pc-windows-gnu \
	wasm32-unknown-unknown
PDF_PYTHON ?= python3
TASKS = abw-checklist abw-checklist-render abw-plan-check acorn-build-in-image acorn-clean acorn-image \
	acorn-push acorn-push-docker acorn-push-ghcr acornd-build-linux-amd64 acornd-build-linux-arm64 acornd-build-windows-amd64 \
	acornd-bundle-linux-amd64 acornd-bundle-linux-arm64 audit bench bench-baseline bench-compare \
	bench-report book brand-images brand-images-check bucket-clean bucket-image bucket-push bucket-push-docker \
	bucket-push-ghcr build build-linux-amd64 build-linux-arm64 build-wasm build-windows-amd64 \
	changelog changelog-release check-completions check-dependencies check-release-apps check-release-crates \
	check-version check-wasm ci-retry ci-watch clean cli-starter cli-starter-check completions \
	cover cover-all cover-clean deck-design deck-design-once deck-test design-preview desktop-bot-test desktop-build \
	desktop-check desktop-companion desktop-dev desktop-dev-test desktop-package-dev desktop-package-manual \
	desktop-preview-brew-check desktop-preview-cask desktop-preview-cask-check desktop-publish-manual desktop-publish-preview-cask desktop-release-candidate \
	desktop-release-publish desktop-release-review desktop-release-tools-test desktop-save-diagnostics desktop-signing-status desktop-ui-test \
	doc formal fuzz fuzz-repro help help-cli \
	homebrew-formula lint linux-package-amd64 linux-package-arm64 linux-packages mcpb \
	oakley-preview ontology ontology-check ontology-evaluate ontology-migrate ontology-projection \
	ontology-test ontology-validate ontology-view pslint publish-site release-checksums release-download \
	release-list release-retry release-version release-view release-watch rust-image \
	rust-image-amd64 rust-image-arm64 rust-publish-ghcr rust-push rust-push-ghcr rust-push-savannah \
	setup shellcheck site site-test sqlcheck storybook storybook-build storybook-test \
	test test-acp test-ci test-ollama test-openai test-quick \
	test-slow test-webmcp test-webmcp-package version web-build web-check \
	web-cli web-deps web-dev web-doctor web-editor-bundle web-fix \
	web-format web-lint web-map web-package web-pages web-pages-check \
	web-prepare web-preview web-publish web-setup web-skill web-stop \
	web-test web-test-engines web-test-pages web-test-wasm web-theme-test \
	web-themes yamllint
TEST_OLLAMA_BASE_URL ?= http://localhost:11434
VERSION = `awk -F ' = ' '$$1 ~ /^version/ { gsub(/["\r]/, "", $$2); printf("%s",$$2) }' Cargo.toml`
WASM_PACK_BUILD_ARGS =
DESIGN_SYSTEM_PORT ?= 8000
WEB_BASE_PATH ?= /
WEB_PORT ?= 8080
WEB_DEV_HOST ?= $(if $(filter 1,$(WEB_DESKTOP)),127.0.0.1,0.0.0.0)
WEB_PUBLIC = target/dx/acorn-web/release/web/public
SITE = target/site

ifeq ($(OS),Windows_NT)
CLEAN_BIN_CMD = pwsh -NoProfile -Command "if (Test-Path ./bin) { Remove-Item -Recurse -Force ./bin }"
COVER_JOBS ?= --jobs 1
# System32's bash.exe is the WSL launcher, so bash recipes use the bash.exe beside Git for Windows' own git.
GIT_BASH = $(subst /mingw64/libexec/git-core,/bin/bash.exe,$(shell git --exec-path))
SCRIPT_BASH = $(if $(findstring /bin/bash.exe,$(GIT_BASH)),"$(GIT_BASH)",bash)
WRITE_SHA256 = pwsh -NoProfile -Command "(Get-FileHash -Algorithm SHA256 -LiteralPath '$(1)').Hash.ToLowerInvariant() + '  $(1)' | Set-Content -Encoding ascii -LiteralPath '$(1).sha256'"
else
CLEAN_BIN_CMD = rm -rf ./bin
COVER_JOBS ?=
SCRIPT_BASH = bash
WRITE_SHA256 = if command -v sha256sum >/dev/null 2>&1; then sha256sum "$(1)" > "$(1).sha256"; elif command -v shasum >/dev/null 2>&1; then shasum -a 256 "$(1)" > "$(1).sha256"; else echo "A SHA-256 utility (sha256sum or shasum) is required" >&2; exit 1; fi
endif

.PHONY: $(TASKS)
