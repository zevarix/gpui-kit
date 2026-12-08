# Public-API qualification diagnostics

These exact files were tested against production source
`9be8874a83859fa2e001a3af2a09e73f0835ace6`. They are preserved reproduction
fixtures, outside Cargo's automatic test-target directory. They do not modify
Base or implement a correction.

| Fixture | SHA-256 | Recorded result |
| --- | --- | --- |
| `scroll_bounce_merge_probe.rs` | `fe2b91c56420e29e6304c89f900a0982ed0de480c2f350d61003e1cadc97467b` | Mac Pre and Fast: 5 passed / 6 failed each |
| `textarea_scroll_bounce_refresh_probe.rs` | `baacbc0eed48530f5f8346290c2fd5c090b20c63453adf163091be34776c7792` | Mac and Windows, both backends: 1 passed each |

Use an isolated checkout of the exact tested production revision. Copy the
selected fixture into `crates/kit/tests/` only after checking that a file with
that name does not already exist there. Keep the current lockfile and backend
pins. Run these commands from the workspace root, using an isolated target
directory as appropriate:

```sh
cargo +1.100.1 test -p gpui-kit --test scroll_bounce_merge_probe --features test-support --locked -- --nocapture --test-threads=1
cargo +1.100.1 test -p gpui-kit --test scroll_bounce_merge_probe --features gpui-fast,test-support --locked -- --nocapture --test-threads=1

cargo +1.100.1 test -p gpui-kit --test textarea_scroll_bounce_refresh_probe --features test-support --locked -- --nocapture
cargo +1.100.1 test -p gpui-kit --test textarea_scroll_bounce_refresh_probe --features gpui-fast,test-support --locked -- --nocapture
```

The six nested failures are expected on the uncorrected merged candidate. Do not
insert redraws between deliberately same-frame dispatches or weaken the assertions
to obtain a green result. The paired inner/outer release cases use identical
explicit fresh-frame and clock treatment. Windows textarea commands use Rust
1.100.0 and the explicit Fast feature selection recorded in its manifest.

The [qualification report](../../../../CONTROLLED-SORTABLE-MERGE-QUALIFICATION.md)
and [correction proposal](../../../../CONTROLLED-SORTABLE-BASE-CORRECTION.md)
explain the intended behavior, controls, native reproduction, and limitations.
