# Base wheel lifecycle contribution notes

## Current state

The recorded Mac and Windows qualification is complete within the [report](BASE-WHEEL-LIFECYCLE-QUALIFICATION.md), with inherited failures preserved. The focused source branch is published in the fork. Contributor/person review, upstream submission and upstream acceptance remain separate. No upstream issue, comment or PR and no Fetcher implementation was performed.

| Purpose | Exact source |
|---|---|
| Focused contribution, pushed/read back | [`c35e463cc60ac8dd760e5a145c37bd23950191d9`](https://github.com/zevarix/gpui-kit/commit/c35e463cc60ac8dd760e5a145c37bd23950191d9), tree `0afda5b337bac1dbb5b5405c0ac8087e8603b239` |
| Focused parent; refreshed fork/upstream main | `4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3` |
| Combined Story qualification | [`4c0c3269c40626be283f8c1a053d2c2325621484`](https://github.com/zevarix/gpui-kit/commit/4c0c3269c40626be283f8c1a053d2c2325621484), tree `aa130edb55c94b017fa6f3d8bf0ac284e8cf4ac9` |
| Separate evidence publication | Docs-only `qualification/base-wheel-lifecycle-20261208` atop combined source |

The [focused comparison](https://github.com/zevarix/gpui-kit/compare/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3...c35e463cc60ac8dd760e5a145c37bd23950191d9) changes exactly five Base files. It contains no Sortable, documentation, dependency or lockfile changes. Combined and focused Base bytes match; Windows CRLF normalization matches Git/Mac LF bytes. A combined Story build retains that source identity.

Earlier `eff2a78c`, `ae432fd7` and `ded9eb2f` are superseded. Their failed and development receipts remain historical evidence, not final qualification.

## Upstream shape

Use one focused Base-only PR from `fix/base-wheel-lifecycle-20261208`. Its private mechanism covers pending starts, acquired ownership, interruption and release across participating ScrollBounce/Input/VirtualList boundaries. Keep the separate Sortable feature and application adoption out of this PR. Preserve the plain-overflow ancestor limitation.

Suggested title: **scroll_bounce: Preserve nested wheel starts and releases**, following recent component-prefix titles such as [#4441](https://github.com/longbridge/gpui-kit/pull/4441), [#4470](https://github.com/longbridge/gpui-kit/pull/4470) and [#4469](https://github.com/longbridge/gpui-kit/pull/4469). The [reusable body](BASE-WHEEL-LIFECYCLE-UPSTREAM-PR.md) leads with the visible problem, private behavior change and scoped evidence.

Refresh main, contribution policy and any corresponding issue before submission. The qualification owner rechecked fork/upstream main and the pushed head on December 8. That snapshot grants no authority for a later upstream action.

## Current contribution requirements

Primary guidance was read at upstream `4a82e129`:

- [CONTRIBUTING.md](https://github.com/longbridge/gpui-kit/blob/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/CONTRIBUTING.md), blob `31e47ca924ae17c0b5786982ee5d6a151e663b8e`.
- [PR template](https://github.com/longbridge/gpui-kit/blob/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/.github/pull_request_template.md), blob `2591a7f6be0b0d1647c78b5d21c5b716b888d20d`.
- [AGENTS.md](https://github.com/longbridge/gpui-kit/blob/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/AGENTS.md), blob `2867df78ca13536f9441afcfd090ead17110f6b7`.
- [Coding Guides](https://github.com/longbridge/gpui-kit/blob/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/website/docs/coding-guides.md), blob `1d6e5bc2503b9c0ebfd98db90d033025a82af2d4`.
- [Accessibility-driven UI testing](https://github.com/longbridge/gpui-kit/blob/4a82e129f4a10a3526c3b4ed0f87e4bf8dccefc3/docs/ACCESSIBILITY-UI-TESTING.md), blob `bf0579757907ceb30b82a4d6122b68c209e940e3`.

Practical requirements for this contribution:

1. Keep the PR focused on one problem, follow existing organization and interaction conventions, and avoid unrelated refactoring or formatting. Kit accepts fully AI-generated contributions; the contributor remains responsible for correctness.
2. Review and test the final change. The Coding Guides expressly require generated code to be reviewed and tested by a person. Independent agent review and CI evidence should be described accurately rather than substituted for that requirement.
3. Run the affected Story behavior and relevant tests. The PR template asks for Story and platform-performance status; leave unperformed checks unclaimed. Current guidance says to request focused native checks only for gaps that automated UI tests cannot cover.
4. For required macOS accessibility checks, the documented launch route is the locally signed Story bundle via `./script/run-story-macos`. Report native observations separately from Rust tests, formatting, and lint.
5. List added or changed public APIs and breaking usage when applicable. The current patch has no public signature changes, so the template permits removing both empty API and breaking-change sections. Explain the intended observable wheel behavior in the description.
6. Keep GPUI core/platform changes upstream of Kit and keep the snapshot dependencies compatible. This proposal uses existing GPUI facilities in Base and changes no backend versions.
7. Do not add a `Closes #...` line without an actual corresponding issue. Kit's guide allows a direct fix PR; it does not impose the separate AccessKit issue-first policy.

The repository's Base-layer restriction already has explicit user authorization for this correction. That authorization does not authorize this agent to submit upstream; this task authorizes preparation only.


## Evidence and remaining acceptance

The [manifest](qa/base-wheel/20261208/manifest.json) binds the scoped evidence. Mac passed 26 new Base tests, 15 unique public diagnostics and 28 Sortable tests per backend; Windows passed 25/12/28. Both platforms passed production-library/integration Clippy, builds and recorded native interactions. Direct focused-source Mac checks separately passed 26 Base regressions and production Clippy per backend.

Mac's existing Fast scroll failures remain 11; Windows remains 12. Broad Base test-Clippy retains raw 101 for three Pre/four Fast pre-existing redundant clones. No suppression or unrelated cleanup was added. The upstream native Lint command at `4a82` does not select Base test targets; our scoped production gate does not claim a whole-workspace CI run.

The final native review retains Fast 008's capture-helper failure and recovery without replaying input. Fast 062 was Medium despite its intended filename; only corrected 062d and subsequent 36-point rows qualify Large. Full-resolution final-row inspection found complete labels, with the overlay scrollbar limited to right padding. Existing gallery-header clipping remains separate.

Both platform applications closed normally; owned tasks/processes/sessions were cleaned up and other workers preserved. Existing Fetcher runtimes and protected state were preserved. Four exact public diagnostics were archived before removing only their owned untracked copies; combined source is clean at unchanged `4c0c3269`.

The Coding Guides' contributor/person review remains outstanding owner acceptance. Agent source/evidence reviews and agent screenshot inspection must remain identified as agent work. Upstream submission requires separate current authority; no upstream submission, merge, release, deployment or Fetcher change was performed.

The [final independent agent verdict](qa/base-wheel/20261208/independent-final-publication-review.json) is stored after artifact hashes are frozen and excluded from its own manifest. Previous qualification reports and evidence remain unchanged.
