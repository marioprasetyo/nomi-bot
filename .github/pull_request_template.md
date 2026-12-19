## Summary
<!-- Briefly describe what this PR changes and why. -->

## TDD & Testing Checklist
- [ ] **TDD**: Tests were written first / alongside the change (Red → Green → Refactor) covering new behavior and edge cases.
- [ ] **Desktop & Engine (`rust/`)**: `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- [ ] **Mobile Rust (`mobile/rust/`)**: `cargo test --workspace` and `cargo clippy --workspace --all-targets -- -D warnings` pass.
- [ ] **Mobile Kotlin (`mobile/`)**: `./gradlew :shared:sdk:testAndroidHostTest :shared:app:testAndroidHostTest` pass.
- [ ] **Coverage**: Reviewed the automated `ci.yml` coverage report comment / step summary (no unexplained regressions).
- [ ] **CI Gate**: Waiting for `ci-gate` to pass before merging.
