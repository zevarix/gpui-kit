# Windows Base scroll qualification evidence

This sanitized evidence bundle binds the bounded Windows qualification to combined commit `4c0c3269c40626be283f8c1a053d2c2325621484` and tree `aa130edb55c94b017fa6f3d8bf0ac284e8cf4ac9`. It does not represent a full-workspace, minimum-Rust-version, or upstream-CI run.

## Verified results

Both pinned backends completed 25 new Base regression tests, 28 focused Sortable integration tests, 12 public diagnostic cases, production Base library Clippy with warnings denied, integration Clippy with warnings denied, and portable native Story builds. The 16 completed native cases cover inner wheel routing and boundary handoff, reversal, flat and group edge dragging, keyboard commit, pointer/keyboard cancellation, nested Tab and Shift-Tab focus continuity, compact dark presentation with Large text, and normal application close. Pre PID 6664 and Fast PID 17460 both exited with code 0. The two backends produced equal statuses, focused-control geometry, selected row geometry, window bounds, and held-pointer state across all 58 frame records.

The existing broad scroll sweep remains 209 passed / 0 failed on Pre and 199 passed / 12 known failures on Fast. The Fast failure names exactly match the retained prior qualification baseline. Broad Base unit-test Clippy remains failed with 3 known `redundant_clone` diagnostics on Pre and 4 on Fast. These failed raw commands are preserved as failures.

## Evidence and provenance

- `automated-checks.json` records commands, exit codes, log hashes, result lines, clean source identity, and binary hashes. Sixteen raw log hashes and result summaries were independently checked on the build host. Raw logs and original receipts remain on the qualified hosts; this file is a sanitized projection.
- `native-case-records.json` retains actions, source receipt hashes, native statuses, selected UI Automation geometry, and source screenshot hashes. All 58 screenshot hashes were independently rechecked on the native host.
- `screenshots/` contains the 12 owned-window screenshots personally inspected by the primary agent. Each local file was hash-matched to its source receipt. Two were also viewed by the independent reconciliation agent. No full desktop capture is included.
- `cleanup.json` combines existing normal-exit/cleanup/preservation receipts with fresh read-only process, task, and tunnel-session checks. No owned Story/helper process or scheduled task remained. Carter and Eng Control had no active tunnel sessions. A newly active Peder session belonging to another workstream, `rf206-baseline-qualified`, was preserved. The installed Fetcher process was still present at the expected installed executable; the earlier exact creation/executable equality receipt is retained separately from this fresh presence check.

Windows checked out source with CRLF under `core.autocrlf=true`; Git index bytes are LF. All five normalized source hashes exactly match the reviewed Mac/Git source.

## Limits

Only the recorded 96-DPI Windows setup was exercised. UI Automation labels, statuses, and geometry do not establish audible screen-reader behavior. The existing gallery header description clips horizontally at compact width with Large text. Viewport-clipped controls can still report `IsOffscreen=false`; focus reachability was judged using pixels and actual geometry. The three additional Mac public cases were not separately rerun on Windows.
