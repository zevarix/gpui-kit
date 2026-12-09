# Controlled Sortable — clean upstream candidate qualification

Date: 2026-12-09. This record qualifies the clean contribution branch for the scoped checks below. Internal qualification files remain on a separate fork branch and are not part of the proposed upstream source diff.

## Candidate and purpose

| Item | Exact value |
| --- | --- |
| Contribution branch | [`feat/controlled-sortable-20261209`](https://github.com/zevarix/gpui-kit/tree/feat/controlled-sortable-20261209) |
| Candidate | [`4be8bc324007e579ed6d8f8aac2b151cbd951110`](https://github.com/zevarix/gpui-kit/commit/4be8bc324007e579ed6d8f8aac2b151cbd951110) |
| Candidate tree | `a823107e0cd068823390518c7c846551ba50e29a` |
| Sole parent / tested upstream base | `67b36e114e8c0a9b84f30719ade0d307207598a5` |
| Source prototype | `4c0c3269c40626be283f8c1a053d2c2325621484` |
| Owning proposal | [longbridge/gpui-kit#4508](https://github.com/longbridge/gpui-kit/issues/4508) |
| Source diff | 14 files, 5,848 additions, no deletions; one commit |

The component lets applications reorder vertical rows and nested groups while retaining authority over collection order, membership, persistence and domain operations. Its stateless public composition uses existing GPUI/Base facilities. The contribution contains the Component implementation, focused tests, a Story, registration, and paired English/Chinese public guides. It does not modify Base, Shell, manifests or the lockfile. Cross-list transfer, virtualization and arbitrary tree reparenting remain outside its contract.

The separate Base wheel correction is already upstream in [#4479](https://github.com/longbridge/gpui-kit/pull/4479), merged as `5ac8a172ad81449bd675ac051c1c456abf0b1c02`. It is inherited through the tested base, not repeated in this contribution.

## Extraction and source binding

All 13 selected files other than `crates/kit/tests/integration/main.rs` have the same Git blobs as prototype `4c0c3269`. The integration entry point was composed from current upstream, preserving its newer conditional `driver` registration and adding only six Sortable registration lines. Removing those six lines reproduces the current base file exactly.

The [scope review](qa/sortable/upstream-20261209/scope-review.json) records every changed path and blob. Both platform receipts record all 14 source hashes. Windows uses CRLF checkout bytes; its LF-normalized hashes and Git blobs match the Mac/Git source for every changed file. Raw checkout hashes are not presented as identical across platforms.

| Unchanged input | Git blob |
| --- | --- |
| `Cargo.toml` | `7f59746f08a52667c34d1e9ccd56a07263e5e67a` |
| `Cargo.lock` | `b11c56a0f30a72e8591597c1fa8bf959cd976c06` |
| `.cargo/config.toml` | `344152257e8e1edc49ade35ea0bc6ec63c1da56e` |

## Exact-candidate automated results

| Check | Intel Mac Pre | Intel Mac Fast | Windows Pre | Windows Fast |
| --- | --- | --- | --- | --- |
| Component library `sortable::` tests | 4 passed | 4 passed | 4 passed | 4 passed |
| Kit integration `sortable` tests | 28 passed | 28 passed | 28 passed | 28 passed |
| Integration-target Clippy, `-D warnings` | Exit 0 | Exit 0 | Exit 0 | Exit 0 |
| Production Component Clippy, `-D warnings` | Exit 0 | Exit 0 | Exit 0 | Exit 0 |
| Native Story build | Exit 0 | Exit 0 | Exit 0 | Exit 0 |

Mac primary checks completed at 2026-12-09T14:31:07.857644+00:00; supplemental production Clippy completed at 2026-12-09T14:33:46.684716+00:00. Windows completed at 2026-12-09T14:22:43.057262+00:00.

The tests are the four focused Component library tests and 28 focused Kit integration tests in each backend/platform configuration. Filtered tests were not run. No whole-workspace result is inferred from these scoped checks.

The Mac main receipt also records scoped `rustfmt --check --edition 2024 --config skip_children=true` over the 12 changed Rust files and `git diff --check` over the exact base/candidate range. Both exited 0. The supplemental Component Clippy run closes the production-package lint coverage gap left by linting the Kit integration target alone.

Both platforms used `--locked`, two Cargo jobs, GPUI Pre 0.3.16 and GPUI Fast 0.1.22. Windows used Rust 1.100.0 (`x86_64-pc-windows-msvc`); Intel macOS used Rust 1.100.1 (`x86_64-apple-darwin`). This does not establish minimum-supported-Rust compatibility.

### Commands and artifact isolation

For each backend (`gpui-pre`, then `gpui-fast`), the command shapes were:

```text
cargo +TOOLCHAIN test -p gpui-component --lib --no-default-features --features BACKEND,test-support --locked -j 2 sortable:: -- --nocapture --test-threads=1
cargo +TOOLCHAIN test -p gpui-kit --test integration --no-default-features --features BACKEND,component,assets,test-support --locked -j 2 sortable -- --nocapture --test-threads=1
cargo +TOOLCHAIN clippy -p gpui-kit --test integration --no-default-features --features BACKEND,component,assets,test-support --locked -j 2 -- -D warnings
cargo +TOOLCHAIN clippy -p gpui-component --lib --no-default-features --features BACKEND,test-support --locked -j 2 -- -D warnings
```

Story builds used:

```text
cargo +TOOLCHAIN build -p gpui-component-story -p gpui-kit-assets --no-default-features --features rust-embed/debug-embed --locked -j 2
cargo +TOOLCHAIN build -p gpui-component-story -p gpui-kit-assets --no-default-features --features rust-embed/debug-embed,gpui-component-story/gpui-fast --locked -j 2
```

`TOOLCHAIN` and `BACKEND` above are explanatory placeholders; the receipts preserve the actual executable paths, arguments, environment, start/finish times, exit codes and log hashes. Windows passes the shared target directory explicitly; Mac sets `CARGO_TARGET_DIR`.

Each platform used an isolated worktree at the exact candidate and a uniquely named pass-through `RUSTC_WORKSPACE_WRAPPER` to partition workspace artifacts from earlier worktrees while reusing registry dependency caches. The wrapper sources and build/run scripts are archived beside the receipts. Source identity, clean status, lockfile integrity and available disk space were guarded through the run. No shared cache was deleted.

Mac retained the earlier qualification's `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0` and explicit Xcode developer directory. Windows retained its existing repository profile and stack configuration, with no inherited debug/incremental override. These are functional validation builds, not performance comparisons.

### Run provenance and warnings

An initial Mac setup attempt omitted the established no-debug/nonincremental overrides. It was intentionally interrupted during the first Component test build, before a test result, after verifying the owned runner and process group. Its runner, logs, receipt and interruption note are preserved under `mac/attempt-1/`. The corrected run is the source of the results above. The interrupted setup is not a product regression or a passing test run.

Mac logs include nonfatal toolchain warnings from `rust-objcopy`: its `@rpath/libLLVM.dylib` could not be loaded while stripping debug information from some build scripts/procedural macros. Story build logs also include an unused optional `gpui` dependency warning in the unchanged assets manifest. No host toolchain repair or unrelated manifest edit was attempted. The completed gates' actual exit codes are recorded; this report does not claim warning-free logs.

The original Windows eight-gate receipt is retained unchanged. Its final receipt adds the two production Component Clippy gates. The Mac primary receipt is likewise retained unchanged, with a separate supplemental Component Clippy receipt.

## Built Story artifacts

| Platform | Backend | Bytes | SHA256 |
| --- | --- | ---: | --- |
| Intel Mac | pre | 229,699,776 | `820b3ed28451eff68263048eb5e7882e44c877f454166b0acf6c3c6ce6969587` |
| Intel Mac | fast | 241,740,416 | `af2d66f06c94b09520ddd0126ba6af2f8ff9b16f920351b0724547482ffe50a6` |
| Windows | pre | 130,169,856 | `ac8c48bcd4118f6bae725bb1142775adb8dcd925da7c191855e5fd4311fb9f99` |
| Windows | fast | 139,822,080 | `28f3b4e57c1788574b637351de968a4f17781ddeab865311b92c94292450fd63` |

Each executable was copied out immediately after its backend build, so the later backend did not replace the retained result. SVG assets were embedded with `rust-embed/debug-embed`. Windows theme files are recorded in its receipt. The Mac artifact receipt records its copied themes and final executable rehashes. No native application was launched or controlled during this clean-branch check; builds alone do not establish fresh runtime behavior.

## Review and earlier native evidence

Two independent agent reviews are bound to this exact candidate: [Rust ownership/lifecycle review](qa/sortable/upstream-20261209/rust-review.json) and [scope, integration and documentation review](qa/sortable/upstream-20261209/scope-review.json). They found no actionable findings in their stated scope. Current Kit repository instructions are authoritative; the Rust standards guidance was advisory. The reviewers did not claim to execute the builds or substitute for contributor/person review.

The [earlier native report](https://github.com/zevarix/gpui-kit/blob/32ac60dbf6e830d8d1d334ec2ae04b6618267940/docs/BASE-WHEEL-LIFECYCLE-QUALIFICATION.md) binds its Mac and Windows Sortable runs to combined source `4c0c3269`, on both pinned backends. It records flat and whole-group edge dragging, child keyboard commit, pointer/keyboard cancellation, nested focus and row reveal, compact dark presentation with Large text, and normal close. Its screenshots, binary hashes and observed scopes keep that historical identity. They are useful evidence for the unchanged Sortable blobs, not native execution of the new clean commit.

The earlier physical trackpad observation established that dragging starts from the dedicated handle rather than arbitrary row content. It did not establish before/after wheel phase or release behavior. OS-posted native input, accessibility-tree inspection and actual audible screen-reader output are separate forms of evidence.

## Remaining acceptance and delivery

The contributor has already read CONTRIBUTING. Full personal review of the new Sortable code and execution of the current clean Story remain unchecked in the [prepared PR description](CONTROLLED-SORTABLE-UPSTREAM-PR.md). The completed personal review of the separate five-file Base correction does not substitute for reviewing this component.

No current platform performance, audible VoiceOver/screen-reader timing, native Linux UI, additional DPI, whole-workspace, minimum-Rust or Retro Fetcher integration claim is made. Existing gallery-header clipping and clipped-control accessibility geometry remain separately documented upstream concerns. No Fetcher application, preferences, drafts or other workers' processes were replaced or closed.

At 2026-12-09 14:30:58 UTC, upstream and fork `main` both resolved to `67b36e114e8c0a9b84f30719ade0d307207598a5`. Proposal #4508 had no comments, and the upstream pull-request query for this exact head branch returned no PRs.

The source branch is ready for contributor review with scoped automation complete. The qualification branch and PR-description file are preparation artifacts; no Sortable PR was submitted as part of this step. Submission, upstream acceptance and downstream dependency migration remain separate actions.

## Evidence index

- [Manifest](qa/sortable/upstream-20261209/manifest.json): source binding, raw evidence Git blobs and SHA256 values, and exact artifact identities.
- [Mac primary receipt](qa/sortable/upstream-20261209/mac/status.json) and [Component Clippy supplement](qa/sortable/upstream-20261209/mac/component-clippy-status.json).
- [Windows final receipt](qa/sortable/upstream-20261209/windows/validation.json) and [original eight-gate receipt](qa/sortable/upstream-20261209/windows/validation-initial-8-gates.json).

Archived text bytes are checked against their source Git blob computed with `git hash-object --no-filters` (or the equivalent raw Git blob hash), as well as the source SHA256 inventory. In particular, the two CRLF Windows JSON receipts retain their raw bytes; Git-filtered/LF-normalized blob identities are not substituted. Process inventories and unrelated private runtime records remain outside the public evidence package.
