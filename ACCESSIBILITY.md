<!-- craft-accessibility:start source=9897ad4c44b84f0a45a053203258378c05a98010 sha256=1fe4dce18fdd0a8252c8d34e2434083d1c4710502b635a32f12991b47ff2de0b -->
# Accessibility

Source: `standards/app-accessibility.md` in [storytold/craft-contrib](https://github.com/storytold/craft-contrib/blob/main/standards/app-accessibility.md); do not edit this copy directly. Propose changes to the shared statement in [`storytold/craft-contrib`](https://github.com/storytold/craft-contrib).

We want people who use screen readers, braille displays, screen magnifiers, voice control, high contrast, large text, reduced motion, or keyboard navigation to be able to get their work done in the Craft applications.

## Supported environments and how accessibility works

The Rust desktop interfaces of the Craft applications use `egui` and **AccessKit** to expose accessibility information to native assistive technologies. Availability and completeness vary by application and platform; see [This application](#this-application) for exceptions:

- **Windows:** UI Automation (for tools such as NVDA, JAWS, and Narrator)
- **macOS:** NSAccessibility (VoiceOver)
- **Linux and FreeBSD:** AT-SPI (Orca)
- **Display and motion:** Light and dark themes, along with ongoing work to honour system high-contrast, text-scaling, and reduced-motion settings
- **Headless and command-line workflows:** Most Craft applications also ship a command-line and automation binary (`<app>-cli`) that can inspect and edit documents from a terminal without using the graphical interface; see [This application](#this-application) below

**Current status:** The Craft suite is in early-alpha development. We use WCAG 2.2 and W3C's [WCAG2ICT](https://www.w3.org/TR/wcag2ict-22/) as practical reference points for user needs ([RFC-0014](https://github.com/storytold/craft-contrib/blob/main/rfcs/0014-accessibility.md)), while manual testing with assistive technologies across every tool and surface is still in progress.

## Known limitations and workarounds

Shared framework improvements are tracked in [storytold/craft-libs#437](https://github.com/storytold/craft-libs/issues/437). Current suite-wide gaps include:

- **Web (WebAssembly):** The shared egui/eframe web runner does not currently forward AccessKit updates to the browser accessibility tree. Do not assume screen-reader support in web builds unless the application documents a verified alternative. Where available, try a desktop build or the command-line interface instead.

- **Custom drawn surfaces (canvases, pages, grids, timelines, node graphs, and layer lists):** Some custom-painted views do not yet publish complete `AccessKit` nodes, caret bounds for magnifiers, or editable states (for example, `AccessKit`'s Windows adapter reporting `Document` nodes as read-only, which can prevent typing echo in screen readers). *Workaround:* Use structured inspector panels where available, or run headless commands through `<app>-cli` when a task does not need direct canvas interaction.
- **Focus in menus, toolbars, and dialogs:** Some popups, menus, or keyboard access-key overlays may leave focus in the underlying document or not yet restore focus cleanly when dismissed. *Workaround:* Press `Escape` to close open popups where supported. If your application supports keyboard access keys, use `Alt` or `F10` for menu or toolbar navigation; where supported, use `F6` to move between major regions.
- **Unannounced state changes:** Shortcuts or background tasks that change state away from focus do not yet consistently announce updates through a live region.
- **Pointer-heavy interactions:** Certain timeline, node-wiring, or object-placement gestures do not yet have non-dragging keyboard alternatives.

See [This application](#this-application) below for repository-specific links and details.

## Reporting an accessibility barrier

If you run into an accessibility barrier, please open an issue using the link in [This application](#this-application) below (or let us know in the [ArtCraft Discord](https://discord.gg/artcraft) if GitHub's issue form gets in the way).

- **No personal disclosure needed:** You never have to disclose a disability or explain why you use assistive technology.
- **Screenshots and recordings are optional:** Plain-text descriptions are always welcome and sufficient.
- **Helpful details to share (when convenient):**
  - What you were trying to do, what happened, and what you expected
  - Application version (or commit) and operating system or browser
  - Input method, display settings, or assistive technology and version (for example, NVDA, JAWS, Narrator, VoiceOver, Orca, screen magnifier, high contrast, text scaling, or keyboard-only)

## How we respond

- **Triage and labels:** Maintainers and triagers label barrier reports with `accessibility` and set priority during triage based on impact—barriers that block a core workflow are treated as high-priority bugs, and barriers that risk losing work are critical.
- **Assistive-technology verification (`needs screen reader test`):** Pull requests that fix a reported assistive-technology barrier or add custom accessibility-tree or focus behaviour with a risk that only a person can judge are labelled `needs screen reader test` so someone using assistive technology can verify a build and share what they observed. The label does not block merging on normal tests and review; if the barrier remains, we reopen the issue.

## Note for contributors and coding agents

`ACCESSIBILITY.md` is a user-facing overview, **not** an extra rule set or audit checklist for coding agents:

- **Follow `AGENTS.md` and [`standards/accessibility.md`](https://github.com/storytold/craft-contrib/blob/main/standards/accessibility.md) for engineering work,** and keep every pull request scoped strictly to its issue. Do not widen an unrelated change to audit or rework surrounding UI.
- **Design for the actual user need—do not overbuild or apply naive readings of standards.** Accessibility guidelines exist to support real workflows and give flexible ways to meet them. Understand what a criterion genuinely requires in context before changing UI: for example, don't restyle a decorative fill or border when other cues already identify a resting button. Apply the 3:1 non-text contrast guidance to the cues people need to identify the control or its state against adjacent colors. A visible focus ring helps identify focus, but cannot make up for a resting control that is otherwise hard to identify. Freehand drawing does not need an artificial keyboard grid. Other pointer-heavy actions still need appropriate non-dragging alternatives as described in the engineering standard.
- **Preserve visual design and shared primitives.** Use shared theme tokens and shared widgets from `storytold/craft-libs` instead of inventing one-off styling, contrast overrides, focus shims, or live-region scaffolding inside an application.
- **Be candid in pull requests.** Automated accessibility-tree checks never prove a change works with a real screen reader; describe only what was actually verified.

## Ownership

Maintained by the `craft-app-team` maintainers in [`storytold`](https://github.com/storytold). Shared updates belong in [`storytold/craft-contrib`](https://github.com/storytold/craft-contrib); repository-specific facts follow below.

## This application
<!-- craft-accessibility:end -->

**ArtCraft** (`storytold/artcraft`) is an interactive AI image and video creation editor.

- **Published application builds:** macOS, Windows and Linux.
- **Command-line and automation interface:** No general-purpose document CLI is documented for the shipped app.
- **Application-specific status:** The currently shipped desktop app uses Tauri and a webview; the separate native Rust/egui implementation is under development. The shared native AccessKit platform description applies to egui interfaces, not the shipped Tauri app. Screen-reader support in the shipped app has not been comprehensively verified.
- **Report an accessibility barrier:** [Open an issue in `storytold/artcraft`](https://github.com/storytold/artcraft/issues/new)
- **Tracked accessibility issues:** [Open issues labelled `accessibility` in `storytold/artcraft`](https://github.com/storytold/artcraft/issues?q=is%3Aissue+state%3Aopen+label%3Aaccessibility)
- **Pull requests awaiting assistive-technology verification:** [Pull requests labelled `needs screen reader test` in `storytold/artcraft`](https://github.com/storytold/artcraft/pulls?q=is%3Apr+state%3Aopen+label%3A%22needs+screen+reader+test%22)
- **Contributor and agent rules for this repository:** [`AGENTS.md`](AGENTS.md)
