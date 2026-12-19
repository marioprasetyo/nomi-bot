---
description: NomiBot TDD, testing, coverage, and PR workflow rules.
---

# NomiBot Engineering Rules

These rules apply to all work across the repository (`rust/`, `mobile/rust/`, and `mobile/`).

## 1. Priority 1 — Test-Driven Development (TDD)

1. **Red → Green → Refactor** for every feature, bug fix, and refactor:
   - **Red**: Write a failing unit or integration test that captures the expected behavior or reproduces the bug before writing production code.
   - **Green**: Implement the minimal production change needed to make the test pass.
   - **Refactor**: Clean up duplication and structure while keeping all tests green.
2. **Keep logic decoupled from UI toolkits** so it stays deterministically unit-testable:
   - **Desktop (`rust/crates/nomibot-desktop`)**: Keep state machines, validation, persistence, and i18n copy in pure modules (e.g., `auth.rs`, `ds::tokens`, `ds::shapes`) and test app state through `DesktopAppState::boot_for_test` / `DesktopAppState::boot_for_test_at`.
   - **Mobile Rust SDK & FFI (`mobile/rust`)**: Test storage, outbox, HTTP/WS behavior, error mapping, and JSON validation against `wiremock::MockServer` and in-memory secret stores.
   - **Mobile Kotlin Multiplatform (`mobile/`)**: Depend on interfaces (e.g., `RemoteClientGateway`) and injectable coroutine dispatchers so controllers and serialization are testable in `commonTest` without Android/iOS emulators.

## 2. Priority 2 — Every Test Must Pass Before Finishing

Never declare a task complete, commit, or merge a PR until **every** applicable suite and lint check passes with zero errors and zero warnings:

- **Desktop & Engine (`rust/`)**:
  ```bash
  cd rust
  cargo test --workspace
  cargo clippy --workspace --all-targets -- -D warnings
  ```
- **Mobile Rust SDK & FFI (`mobile/rust/`)**:
  ```bash
  cd mobile/rust
  cargo test --workspace
  cargo clippy --workspace --all-targets -- -D warnings
  ```
- **Mobile Kotlin Multiplatform (`mobile/`)**:
  ```bash
  cd mobile
  ./gradlew :shared:sdk:testAndroidHostTest :shared:app:testAndroidHostTest
  ```
  > **AGP 9 warning**: KMP library modules using `com.android.kotlin.multiplatform.library` do **not** have a `test` task — running `./gradlew test` quietly skips them. Always invoke `:shared:sdk:testAndroidHostTest` and `:shared:app:testAndroidHostTest` explicitly.

## 3. Priority 3 — Test Coverage Reporting

Every new feature or bug fix must include tests covering the new or modified code paths. Generate and inspect coverage reports locally before finishing significant changes:

- **Desktop & Engine Rust (`rust/`)**:
  ```bash
  cd rust
  cargo llvm-cov --workspace --lcov --output-path coverage/rust-desktop.lcov
  cargo llvm-cov report --json --summary-only --output-path coverage/rust-desktop-summary.json
  ```
- **Mobile Rust SDK & FFI (`mobile/rust/`)**:
  ```bash
  cd mobile/rust
  cargo llvm-cov --workspace --lcov --output-path coverage/mobile-rust.lcov
  cargo llvm-cov report --json --summary-only --output-path coverage/mobile-rust-summary.json
  ```
- **Mobile Kotlin Multiplatform (`mobile/`)**:
  ```bash
  cd mobile
  ./gradlew :koverXmlReport :koverLog
  ```
- **Combined Markdown Summary**:
  ```bash
  python3 .github/scripts/summarize_coverage.py \
    --rust-desktop rust/coverage/rust-desktop-summary.json \
    --mobile-rust mobile/rust/coverage/mobile-rust-summary.json \
    --mobile-kotlin mobile/build/reports/kover/report.xml
  ```

## 4. Pull Requests & Merging

- Work on a dedicated feature branch; never push directly to `main`.
- Keep PRs focused, include a concise summary of tests and coverage, and complete `.github/pull_request_template.md`.
- Every PR and push to `main` runs `.github/workflows/ci.yml`. Wait for the **`ci-gate`** required check (covering Desktop/Engine Rust, Desktop macOS build/tests, Mobile Rust SDK/FFI, Mobile Kotlin KMP host tests, and Coverage Report) to turn green before merging.
