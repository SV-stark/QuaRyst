# Changelog

All notable changes to this project will be documented in this file.

## [0.19.7] - 2026-12-18

### Added
- **Email & E-book Parsers.** Added pure-Rust extractors for `.eml` (headers + plain/HTML body), `.mbox`, `.msg` (legacy OLE2 text runs), `.fb2`, and `.mobi` (`PalmDOC` LZ77 decompression), registered in `COMMON_EXTENSIONS`, plus `"Windows/"` in default `exclude_patterns`.
- **In-Preview Match Navigation & Image Previews.** Added `▲` / `▼` match stepper (`1/N` indicator), `F3` / `Shift+F3` shortcuts, active-match amber outline (`theme::active_match_container`), `Copy Snippet` button on snippet cards, and inline image rendering (`.png`, `.jpg`, `.jpeg`, `.webp`, `.bmp`, `.gif`, `.ico`).
- **Query Syntax Cheat-Sheet & Adjustable Table Columns.** Added a `?` syntax guide popover in the search bar (`ext:`, `size:`, `modified:`, `path:`, `"phrase"~N`, `/regex/`, `word~`, `-exclude`, `F3 / Shift+F3`), plus draggable column dividers in Table view.
- **Dev Hot-Reload Feature.** Added optional `hot = ["iced/hot"]` feature in `Cargo.toml` and removed the unused `log-panics` dependency.

### Fixed
- **Table View Clipping & Light-Mode Contrast.** Wrapped Table cells in `.clip(true)` with `Wrapping::None` to prevent long filenames and paths from overlapping adjacent columns/rows, added `theme::bordered_input()` for inline column filters, added `theme::filter_checkbox()` for visible light-mode checkbox borders, and slimmed the status-bar progress bar to `6px`.

## [0.19.6] - 2026-12-17

### Changed
- **Streaming Parallel Indexing & Lower Memory Footprint.** Replaced buffered per-chunk collection with `parse_chunk_streaming` on a bounded Rayon pool so fast text/code files flush to Tantivy immediately without waiting behind slow PDFs; shrunk scanner `BATCH_SIZE` (`5000` → `250`), `CHUNK_SIZE` (`200` → `64`), and channel capacity (`5000` → `128`) with a `16 MB` byte-budget flush; capped adaptive Tantivy `IndexWriter` heap to `30–64 MB` across `1–4` threads (respecting the `15 MB/thread` floor); and eliminated `doc.content` cloning in `IndexWriterManager::create_tantivy_document` via `Cow<str>`.
- **Cleaner, Jitter-Free Iced UI.** Simplified the top navigation bar, grouped `Aa` / `W` / `Text|File` and `Cards | Table` into segmented pills, reserved fixed slots for clear/search controls and row hover actions to stop layout shifts, replaced separate size/date pills on result cards with a compact metadata line, and wired `iced::window::Event::Resized` to `App.window_height` for accurate Table virtual scrolling.

## [0.19.5] - 2026-12-06

### Fixed
- **XML/EPUB/Office UTF-8 Boundary Crash (`strip_tags`).** Clamped the 12-byte `&` entity lookahead to a valid UTF-8 char boundary (`is_char_boundary`), advanced the iterator by byte index instead of character count, and switched `</script`/`</style` matching to byte-slice comparison — fixing silent `abort()` crashes on EPUB, DOCX, XLSX, ODT, and XHTML files where multi-byte characters (such as `’`) straddled the slice boundary.
- **Synchronous Panic Logging.** Replaced `log_panics` (which emitted to `log` rather than `tracing`) with a custom `std::panic::set_hook` in `src/main.rs` that logs via `tracing::error!` and synchronously flushes panic location and payload to `logs/panic.log` before `panic = "abort"` terminates the process.

## [0.19.4] - 2026-12-05

### Added
- **Single-Instance Window Activation.** Secondary launches and Explorer *"Search with QuaRyst"* invocations now signal the running instance via `activate.port` to restore, focus, and apply any passed folder path.
- **Native Fatal Error Dialogs & UI Error Banners.** Pre-UI startup errors on Windows release builds now display a native `rfd::MessageDialog`, and `app.error` is rendered as a dismissible banner in both Search and Settings views.
- **Toasts & Update Notification Pill.** Added auto-dismissing toast notifications for clipboard copies, settings saves/resets, exports, and non-fatal errors, plus a clickable header pill when a new GitHub release is available.
- **Onboarding & Quick Access.** Added a first-run *"Get Started"* CTA (`Add Folder to Index` / `Index My Documents`) when zero files are indexed, a **Pinned Quick Access** card on the welcome screen, and actionable buttons on the empty-results screen (`Clear All Filters`, mode switch, `Manage Folders`).
- **Filter Visibility, Cancellation & Settings Controls.** Added active filter chips for date/size/column filters, a filter count badge on the collapsed sidebar, a `Cancel` button on indexing progress, tooltips on icon controls, rebuild confirmation, `Open Data Folder`, `Reset to Defaults`, and toggles for `auto_index_on_startup` and `enable_ocr`.

### Changed
- **Incremental Startup Sync.** Launching QuaRyst now runs `SyncIndex` against configured directories instead of wiping and rebuilding the entire index on every start.
- **Seamless Search & Preview Flow.** Search input auto-focuses on launch and global hotkey summon; typing preserves existing results during debounce instead of flashing empty; the top visible result is auto-selected; `Copy File Path` moved to `Ctrl+Shift+C` so `Ctrl+C` works normally in text inputs; code previews use `InspiredGitHub` highlighting in Light mode; and Settings theme selection uses a 3-way `System | Light | Dark` control with inline global hotkey validation.

### Fixed
- **Window Focus & Multi-Folder Indexing.** Stopped minimizing the window on every focus loss (`WindowUnfocused`) and replaced parallel loop cancellation with sequential `start_indexing_dirs` so multi-directory scans complete reliably.
- **Layout, Navigation & Lifecycle.** Respected `show_preview_panel = false` in the search layout, cleared `is_loading_preview` on `PreviewFailed`, scoped keyboard navigation to `Tab::Search` respecting Table `column_filters` with `scroll_to`, removed fixed-height spacers in Cards view to prevent scroll jumps, cleaned up global hotkey polling threads on change, and added missing Lucide icon mappings.

## [0.19.2] - 2026-11-19

### Fixed
- **Windows MSI Installer Integration.** Added Start Menu and Desktop shortcuts (`DesktopShortcutFeature`, enabled by default), wired `assets/icon.ico` to `ARPPRODUCTICON` (`DisplayIcon` in Settings → Apps), updated the MSI product display name to `QuaRyst`, and added `allow-dirty = ["msi"]` in `Cargo.toml` so `cargo-dist` preserves the customized `wix/main.wxs`.
- **Branding & Repository Cleanup.** Replaced remaining `FindAll` UI labels in the search bar, welcome hero, and settings panes with `QuaRyst`, and updated the self-updater, installer, docs, and release configs to point to `https://github.com/SV-stark/QuaRyst`.

## [0.19.1] - 2026-11-19

### Added
- **Windows MSI Installer.** Enabled `msi` installer builds via `cargo-dist` (`wix/main.wxs`), publishing `quaryst-x86_64-pc-windows-msvc.msi` alongside the existing archive and script installers.

## [0.19.0] - 2026-11-17

### Added
- **Richer Query Syntax & Tokenizer (Schema 5.0.0).** Added custom `quaryst_words`
  tokenizer (CJK character-level indexing, >40-char and >12-digit token filtering),
  prefix-by-default word matching, `"phrase"~N` proximity, `word~` / `word~2` fuzzy
  terms, `/regex/` inline patterns, `-negation` on all clauses, `~` range syntax for
  `size:` and `date:`/`modified:`, and a recency tie-breaker in relevance scoring.
- **Table View & Inline Column Filters.** Added a `Cards | Table` toggle with
  clickable 3-state sort headers (`Name`, `Modified`, `Path`, `Type`, `Size`) and
  inline per-column filter inputs.
- **Matches-Only Preview Toggle.** Added a `Full Text | Matches (N)` toggle in the
  preview pane showing only matching lines with line numbers.
- **Drag-and-Drop Folder Indexing.** Dropping a folder onto the window adds it to
  `index_dirs` and starts indexing immediately.
- **Windows Safety & Background Throttling.** Added `should_skip_file` to skip `~$`
  Office lock files and Windows `REPARSE | OFFLINE | RECALL_ON_DATA_ACCESS` cloud
  placeholders, plus `THREAD_MODE_BACKGROUND_BEGIN` on indexing/watcher threads.
- **UTF-16 BOM & Binary Detection.** Plaintext fast path now decodes UTF-16 LE/BE
  BOMs, rejects binary payloads containing null bytes, and falls back to Latin-1.

### Changed
- **Purged `xberg` in Favor of Pure-Rust Native Parsers.** Replaced `xberg` with
  `unpdf` (`0.55.0`, `default-features = false`, `fast-parse`) for PDFs, `zip`
  (`9.6.1`) + streaming XML/RTF tag strippers for OOXML/ODF/EPUB/RTF/HTML/SVG/KML,
  and `legacy_binary` for `.doc`/`.xls`/`.ppt`, running synchronously on Rayon.
- **Synced Default Extensions (`COMMON_EXTENSIONS`).** Updated `src/settings.rs`,
  `README.md`, and `agents.md` to match all 88 natively supported extensions.
- **Dependency Updates (`cargo update`).** Updated `arc-swap`, `aws-lc-rs`, `cc`,
  `clap`, `encoding_rs`, `flate2`, `globset`, `ignore`, `notify`, `openssl`, `rand`,
  `rustix`, `smallvec`, `ureq`, `uuid`, `zstd`, and others.

### Fixed
- **Manifest Warning.** Removed redundant `package.homepage` from `Cargo.toml`.

## [0.18.4] - 2026-11-02

### Added
- **`shadcn-iced` Integration (v0.3.0).** Integrated `shadcn-iced` and `shadcn_iced_core`
  into the UI stack, bundling Geist, Geist Mono, and Lucide fonts and establishing a
  unified, token-based design system across the application.
- **`shadcn_iced::separator` Layout Dividers.** Replaced overlapping container borders
  with explicit 1px horizontal and vertical separators between panels (Sidebar,
  Results, Document Preview, Top Navigation, and Status Bar).

### Changed
- **Design Tokens & Theme Synchronization.** Refactored `src/iced_ui/theme.rs` to derive
  all surfaces, cards, borders, text, and accent colors from `shadcn_iced::tokens(theme)`
  under the Zinc preset with Blue accents for both Light and Dark modes.
- **Card & Container Polish.** Refactored `result_card_normal`, `result_card_hover`,
  `result_card_selected`, and `padded_card_container` to feature uniform 1px borders,
  8px radii, and subtle elevation drop shadows. Window-level top and bottom bars
  now render flush against window bounds rather than floating with rounded borders.
- **3-Column Layout Symmetry.** Enforced balanced 50/50 proportional sizing
  (`Length::FillPortion(1)`) between the search results list and document preview pane,
  eliminating erratic panel flexing.

### Fixed
- **Clippy & Best Practices.** Fixed `clippy::assert-is-empty` across all unit and
  integration tests, resolved missing markdown backticks in doc comments, and corrected
  unresolved intra-doc links in `searcher.rs`, `snippet.rs`, and `startup.rs`.
- **Cargo Build Configuration.** Explicitly configured `rustc-wrapper = ""` in local
  `.cargo/config.toml` to prevent external compiler cache wrappers from interfering
  with C/C++ build steps in dependencies.

## [0.18.3] - 2026-10-22

### Added
- **Bounded stored content preview (schema 4.0.0).** The Tantivy index now
  stores the first ~4 KB of each document's extracted text as a `content_preview`
  field (`STORED` only). Snippets are rendered from this stored excerpt during
  result assembly, eliminating the per-query disk re-read that dominated search
  latency (Phase B). Disk extraction via `crate::snippet` remains as a fallback
  for matches that fall outside the preview window or for case-sensitive queries
  that need `case_match` from the full text.

### Changed
- Ran `cargo update`: bumped `xberg` 1.3.9 → 1.3.10 (and `xberg-native-pdf` /
  `xberg-tesseract` to match), plus routine patch updates across the dependency
  tree (ureq, webpki-roots, zip, zstd-sys, zerocopy, serde_yaml → yaml_serde,
  and others). No API breakage; `cargo check` and the full test suite pass.
- `commands::search::search_query_internal` now only extracts from disk for
  results whose stored snippet is empty (deep matches) or when case-sensitive
  filtering is active. The common case costs zero disk I/O.

### UI Polish
- **Inter font** (variable) bundled and set as default typeface. Lucide icons
  remain for icon glyphs.
- **Rounded corners** (8 px) on all containers, sidebars, and cards — was
  sharp 0 px rectangles.
- **Drop shadows** on result cards, sidebar, and padded cards for depth.
- **Spacing scale** (4 / 8 / 12 / 16 / 24 / 32 px) constants added to theme
  for consistent layout.
- **Loading spinner** (`iced_aw`) replaces the plain "Searching..." text.
- Added `iced_aw` dependency (spinner, badge, card widgets).

### Performance & UX
- **Virtual scrolling** in results panel: only visible rows + buffer are
  rendered; spacers maintain scroll position. Reduces per-frame widget count
  from ~2,000 to ~20 for large result sets.
- **Batch operations**: Ctrl+click to select multiple results; toolbar appears
  with Copy Paths, Open All, Reveal All, Clear. Selection state tracked by
  file path.
- **File type icons**: result rows now show extension-specific Lucide icons
  (code, image, spreadsheet, video, archive, etc.) instead of a generic file
  icon.
- **ReloadPolicy::Manual**: reader no longer auto-polls for external commits;
  `IndexManager::commit()` already calls `reload()` immediately, so live
  updates propagate without the previous delay.
- **CompactString for SearchResult.file_path**: small paths avoid heap
  allocation; reduces per-query allocation in the search hot path.

### Notes
- `xberg` 1.3.10 is a patch release; no extraction behaviour changes expected.
  If snippets or previews regress, pin back to 1.3.9 via `Cargo.lock`.
- Schema bump 3.0.0 → 4.0.0 triggers an automatic index rebuild on first
  launch after upgrade. The old index is rotated aside as a backup.

## [0.18.2] - 2026-10-05

No behaviour change. The search screen is split into panels.

### Changed
- **`search.rs` (1,647 lines) is now `search/`**, split along the dependency graph
  which turned out to be acyclic: `mod` (shell — top nav, banners, three-column
  layout, status bar), `filters` (sidebar sections and active-filter chips),
  `results` (list and empty states), `preview` (right-hand document pane),
  `welcome` (start screen), `context_menu` (right-click overlay), and `snippet`.
  The largest file is now 410 lines, down from 1,647.
- `snippet.rs` is its own module because it is the only piece of presentation
  shared by the results list and the preview pane: both render the same
  `<b>`-marked fragments, so escaping and wrapping changes have to apply to both
  at once. Duplicating it, or giving it a single owner, would let the two drift
  silently.
- Only the panel entry points are `pub(super)`. `search_view` remains the sole
  public item.

### Verification
- Confirmed as a pure move: every code line of the old file appears in the new
  set, except nine signatures that gained `pub(super)`, two paths that were
  rewritten (`super::FileItem` → `FileItem`, `super::ContextMenuState` →
  `ContextMenuState`), and the import blocks. The remaining differences are
  `cargo fmt` reflowing long widget calls across the new indentation, whose
  string contents were checked byte-identical.

### Known gaps
- `filters.rs` (410) is the largest remaining panel file. It is cohesive — six
  filter sections plus their per-option button builders — but could be split per
  filter if that granularity is wanted.
- `settings.rs` (543) has not been touched and is now the largest file in the UI
  layer.
- `app_purge_directory` is a backend operation living in `commands.rs`. It
  returns a `Message`, so it is dispatch-adjacent, but it belongs in `commands/`.

## [0.18.1] - 2026-10-05

No behaviour change. `iced_ui` is split into modules matching the Elm
architecture the project already documented.

### Changed
- **`iced_ui::mod` is now 47 lines of wiring** (was 2,332). The architecture
  claimed in `AGENTS.md` had never been reflected in the file layout; the
  message enum, the `App` struct, `update`, `view`, `subscription`, and the test
  suite all lived in one file together with the window entry point. It is now
  `state` (model), `commands` (update), `run` (view + wiring), `subscription`
  (event streams), `model` (view models and formatting), `hotkey`, and `tests`.
  The public surface is unchanged.
- Two helpers were unified while being moved: the theme mapping existed twice,
  once in `App::new` (before an `App` exists) and once in
  `App::resolve_is_dark`, and could drift. Both now call one function.
- 17 new tests (163 total). `model` and `hotkey` were previously untestable in
  isolation because they lived inside the monolithic module; they are now pure
  functions over data and are covered directly, including multibyte formatting,
  out-of-range timestamps, and modifier-only hotkey rejection.

### Known gaps
- `commands.rs` (817 lines) and `state.rs` (798) remain large by design: `update`
  is the complete dispatch table, and the compiler's exhaustiveness guarantee is
  worth more than splitting it by message group. Both are annotated with the
  reasoning.
- `search.rs` (1,647 lines) is now the largest file in the UI layer and has the
  same structural problem `mod.rs` had. Untouched here; it is the next target.
- `app_purge_directory` is a backend operation living in the UI layer. It
  returns a `Message`, so it is dispatch-adjacent, but it belongs in
  `commands/`.

## [0.18.0] - 2026-10-05

The index is rebuilt automatically on upgrade: the Tantivy schema version moved to
`3.0.0` and the `content` field is no longer stored. See "Removed" below for why.

### Added
- **MCP server (`2025-03-26`) on `127.0.0.1:9095`, replacing the bespoke IPC
  protocol.** The old endpoint spoke a one-line-token/one-line-query format that no
  agent could speak. It is now a JSON-RPC 2.0 HTTP endpoint exposing four read-only
  tools — `search`, `search_filenames`, `read_file_text`, `index_stats` — with
  JSON-Schema'd arguments so clients can validate before calling. Auth reuses the
  existing per-user token, compared in constant time; the body is capped at 64 KB;
  notifications get no response body, per JSON-RPC.
- Snippets are now rebuilt from each file on demand (`snippet` module) rather than
  read out of the index's doc store. Bounded to 50 extractions per query and cached
  by `(path, mtime, size, terms)`.
- 32 new tests (147 total), covering MCP auth and dispatch, schema/dispatch
  agreement, argument validation, snippet rendering including multibyte text, and
  the live-settings regression below.

### Fixed
- **Settings that did nothing until you restarted the app.** The scanner held its
  own `AppSettings` clone taken at startup, so `custom_extensions`,
  `use_gitignore`, the file-size limit, indexing threads, and OCR were all inert
  until relaunch. It now shares the same live cell as the app state and the watcher,
  which is the same class of bug previously fixed for the watcher alone.
- **"Minimize to system tray on window close" was a lie.** There was no close-request
  handler anywhere, so closing the window quit the app; the checkbox only decided
  whether a tray icon was created, and the toggle was never even persisted. There is
  now a real close handler, and the choice survives a restart.
- **"Match Case" did nothing.** `case_sensitive` reached the query parser for the
  `path:`/`title:` substring filters but was never applied to the text query, so
  full-text matching was unconditionally case-insensitive. Tantivy's `default`
  tokenizer lowercases the index, so casing is now enforced as a post-filter against
  the re-extracted document text — free, since that text is read anyway for snippets.
- **The theme toggle destroyed your choice and was not persisted.** It overwrote the
  stored value with an explicit Light/Dark on first click, discarding `Auto`, and
  never wrote to disk. It now cycles System → Light → Dark, persists, and `Auto`
  reads the real OS preference (`AppsUseLightTheme`) instead of always meaning light.
- **"Respect .gitignore" was never persisted.** The handler flipped an in-memory
  field and returned `Task::none()`.

### Changed
- **The index no longer stores document text.** `content` carried `.set_stored()`,
  which wrote every extracted document body into the doc store, so the index grew
  with the corpus and each hit had to be fully decompressed just to render one line
  of snippet. Snippets come from the file instead. This is why the schema version
  moved to `3.0.0` and an automatic reindex is required.
- The legacy raw-TCP IPC server is kept for existing scripted clients but is no
  longer started; it is marked deprecated.

### Known gaps
- **Document extraction still runs in-process.** It parses untrusted files on the
  same threads as the UI, under `panic = "abort"` with no `catch_unwind`, so one
  malformed PDF or decompression bomb can kill the app — potentially while Tantivy
  holds uncommitted documents. Isolating extraction in a restartable child process
  is the next structural change; it was scoped but deliberately not landed here.
- `index_stats` reports documents returned, not total matches. A real hit count
  needs a second counting pass.
- Snippet generation is capped at 50 files per query, so results beyond that show no
  snippet.

## [0.17.0] - 2026-10-03

Indexes are rebuilt automatically on upgrade: the Tantivy schema version moved to
`2.1.0`. Local integrations that scripted the search endpoint need the IPC token
(see Security).

### Added
- **Right-click menu on results.** Right-clicking a row emitted `ShowContextMenu`,
  which no handler matched, so the gesture did nothing. The menu offers Open,
  Show in folder, Copy full path, and Pin/Unpin.
- **Double-click to open a result.** Iced's `MouseArea` exposes only single- and
  right-click, so there was no pointer-driven way to open a file at all — only the
  Enter key worked. Double-clicks are now reconstructed by timing two presses on the
  same row, and the action is configurable (open / show in folder / preview only)
  via the previously inert `double_click_action` setting.
- **Recent searches on the start screen.** Search history was recorded and
  persisted but never surfaced anywhere, so the feature was invisible. Submitted
  queries are now ranked by frequency, listed on the welcome screen, clickable to
  re-run, and clearable. Turning the setting off also discards what was collected.
- **Working font-size setting.** `font_size` was persisted but never applied —
  every text size in the views is a literal. All 135 of them now route through
  `theme::fs`, so the Small/Medium/Large picker resizes the whole interface.
- **`Esc` key.** Dismisses the context menu, then the selection, then the query.
  Without it the context menu had no keyboard dismissal path.
- **`Ctrl+F` actually focuses the search box.** The shortcut was advertised on the
  welcome screen but no handler was bound to it.
- Optional `ocr` cargo feature for scanned-PDF/image text extraction. Off by
  default because `xberg-tesseract` downloads and CMake-builds Leptonica and
  Tesseract from source, which would otherwise require network access, CMake, and
  a C/C++ toolchain on every machine that builds the project.
- Generation-based cancellation (`scanner::cancel`) that reliably stops indexing
  runs, including the blocking stages that `JoinHandle::abort` cannot reach.
- `IndexManager::search_blocking` and `IndexManager::remove_documents_batch` for
  callers already on a worker thread.
- `MetadataDb::paths_under` and `MetadataDb::remove_files` for bulk, single
  transaction directory removal.
- `CancelToken::check`, `IndexingReport`, and `WatchList` helpers for tooling.
- `system::startup::sync_auto_start` and `system::context_menu::sync_context_menu`,
  which reconcile the stored settings against the real OS registration at launch.
- 21 new tests (115 total), covering the operator DSL, end-to-end search and
  filtering, the scanner pipeline, cancellation, watcher bursts, metadata
  batching, directory purging, filename-index persistence, IPC token
  generation, settings migration, the settings-save path reaching the shared
  cache, and the new UI state transitions.

### Fixed
- **"Start automatically at boot" and "Add to the right-click menu" were lies.**
  Both checkboxes flipped a persisted setting and did nothing else — no registry
  write ever happened. They now perform the real registration on a blocking thread,
  revert the checkbox and surface the error if it fails, and are reconciled against
  the OS state at launch so the setting and reality cannot drift apart.
- **Settings text fields could not be cleared.** `max_results` was a `usize` written
  through on every keystroke, so an unparseable value (including empty) silently
  snapped the box back. `exclude_patterns` was worse: the view rendered
  `join(", ")` while the handler split on `,` and dropped empties, so typing a
  separator re-flowed the text under the cursor. Both now own their raw text and
  commit on submit, on Save, and on leaving the Settings tab. `max_results` is
  clamped to a usable band, and unparseable input keeps the previous value.
- **Settings could be written back over an unsaved edit.** `save_settings` took
  `&self`, so any unrelated toggle persisted the document while a typed-in value
  was still pending. Every write now folds the pending text in first.
- **UI settings saves never reached the running workers.** The UI's `save_settings`
  re-implemented persistence instead of calling `save_settings_internal`, and the
  partial copy skipped the `settings_cache` update and the watcher reconfiguration.
  Editing exclude patterns or custom extensions wrote them to disk while the
  scanner and watcher kept using their startup values, so the change appeared to do
  nothing until restart. Both now go through the single save path, and a failure is
  reported to the user rather than discarded.
- **Settings were not durable.** The save wrote a temp file and renamed it without
  flushing, so a power loss could leave an empty `settings.json`. It is now synced
  before the rename, and a failed rename cleans up the temp file.
- **Leaving the Settings tab discarded edits** made but not submitted.
- **Silent index corruption.** The scanner's final flush was gated on
  `!doc_batch.is_empty()`, so cancelling an index run just after a batch
  boundary discarded every accumulated metadata row and filename entry and
  skipped the commit entirely.
- **Silent partial indexes.** All indexing write errors were discarded with
  `let _ =`; a failing Tantivy writer produced an incomplete index alongside an
  "All files indexed" status message. Errors are now logged, counted, and
  returned to the caller.
- **Lost index runs.** The index was only committed at the very end of a scan, so
  a crash, kill, or power loss during a multi-hour run discarded everything. It
  now commits every 4 batches.
- **Orphaned indexing runs.** Cancelling a run called `abort()` on its async task
  and immediately reset the shared cancel flag to `false`. The run's
  `spawn_blocking` stages cannot be aborted, so they kept writing into the index
  alongside the newly started run.
- **Every result showed a generic "FILE" badge.** The `extension` field was
  indexed as `STRING` but not `STORED`, so it always read back as `None` and the
  file-type badge and icon were never correct.
- **`path:` and `title:` operators did nothing.** They were parsed and stripped
  from the query text but never applied, so they silently returned unfiltered
  results. They are now applied per-document, with the query cache key extended
  to cover them.
- **Inconsistent query syntax.** Two divergent parsers handled the operator DSL,
  so the same query returned different results depending on whether it came from
  the window or from `--cli`. The UI copy's `modified:today` meant "last 24
  hours" rather than "since midnight". `ParsedQuery` is now the single source of
  truth.
- **Search crash on open-ended date filters.** The "no upper bound" timestamp
  sentinel overflowed inside Tantivy's `DateTime::from_timestamp_secs`, panicking
  the search thread for any query with only a lower date bound — which includes
  the sidebar's Modified filters. The release profile uses `panic = "abort"`, so
  this terminated the app.
- **Query corruption.** The parser removed operators with a per-operator
  `String::replace`, which was O(n²) and stripped the first *textual* match, so
  repeated operators ate unrelated words.
- **Repeated `ext:` operators overwrote each other** instead of forming an OR
  set.
- **Two instances could share one index.** When the lock was held but the
  recorded PID looked stale, the app logged "Continuing anyway" and started
  anyway. A stale lock is now reported and the app declines to start.
- **Ctrl-C did nothing.** It set a shutdown flag whose log message promised
  "committing index..." but which nothing read. Background threads are now signalled
  and the runtime is drained before exit.
- **Watcher excluded nothing.** The shipped exclude defaults carry a trailing
  slash (`.git/`, `target/`), which `globset` compiles as a literal and never
  matches. The watcher was re-indexing everything under `node_modules` and
  `target` while the scanner skipped it.
- **Watcher rebuilt wrong paths.** The USN journal watcher reconstructed every
  event as `C:\<name>`, correct only for files in the drive root, so events for
  subdirectory files were dropped or indexed under a bogus path.
- **Settings changes did not apply.** `custom_extensions` and
  `exclude_patterns` edits had no effect until restart, and the watcher disagreed
  with the scanner about which files to index. Both are now pushed to the live
  watcher on save.
- **Metadata database recovery failed on Windows.** `drop(db)` ran on a shadowing
  binding, leaving the real handle open, so renaming a corrupt database failed
  with "Access is denied" and the error was discarded.
- **Removing a folder could delete a sibling's index.** Prefix matching treated
  `docs-archive` as living under `docs`. Matching is now component-aware.
- **Selection of a stale result could panic.** The results list can shrink between
  a click being emitted and the message being handled.
- `format_date` no longer unwraps on the render path, and `run_ui` returns an
  error instead of panicking.
- The Explorer context-menu registration silently wrote an empty `command` value if
  the executable path could not be resolved, leaving a broken verb in the shell. An
  unresolvable path is now an error.
- Selecting Filename mode while the filename index is disabled failed deep in the
  search layer with an opaque message. It is now refused up front, and the mode is
  left if the setting is turned off while it is active.

### Security
- The local search endpoint on `127.0.0.1:9095` was unauthenticated with no input
  length cap, so any local process could dump every indexed path. It now requires
  a per-user token from an owner-only file, caps query length, bounds concurrent
  connections, and backs off instead of spinning when `accept` fails.

### Changed
- **Removed dead settings that could not do anything.** `fuzzy_matching` and
  `show_file_extensions` were persisted but had no consumer and no unambiguous
  meaning; inventing semantics for them would have been worse than dropping them.
  `double_click_action`, `font_size`, `search_history_enabled`, and
  `filename_index_enabled` were equally inert but had obvious intent, so they are
  wired up instead. Existing `settings.json` files carrying the removed keys still
  load unchanged (covered by a test).
- **Collapsed duplicated persistence paths.** Search history and pinned files each
  had a dedicated command that re-implemented the ranking and wrote the whole
  settings document, racing the normal save path and double-counting entries. Both
  are now ordinary settings mutations.
- **Removed duplicate types.** `FilenameSearchResult` and `FilenameIndexStats` were
  declared twice — once in `models`, once in `indexer::filename_index` — with every
  hit converted field by field. The `models` copies are gone.
- **Removed dead code:** the orphan `commands/autostart.rs` (a second, unused
  registry implementation next to `system/startup`), `system/compression.rs` and
  its `zstd` dependency, the unreferenced `self_update` installer, the folder
  picker that `Message::PickFolder` had superseded, the unused
  `parsers::{list_supported_extensions, is_supported_file}`, `TermHighlighter`,
  `models::RecentFile`, and five message variants that were handled but never
  emitted.
- **Symlinks are no longer followed** when scanning. `follow_links(true)` with no
  loop detection let a self-referential junction make a scan descend until the
  disk filled.
- **The walk depth limit of 20 was removed.** It silently omitted deep files —
  common inside `node_modules` — with no error anywhere.
- The filename index now publishes a single atomic snapshot. Previously the entry
  list and its FST lived in separate `ArcSwap`s updated in different orders, so a
  search could pair a fresh list with a stale FST.
- Filename-index persistence uses write-to-temp plus rename; an interrupted write
  can no longer leave an index that fails to load on the next start.
- Watcher bursts are collapsed per path and re-parsed with bounded concurrency,
  instead of one blocking document extraction per event, serially.
- Removing an indexed directory issues one batched delete and one transaction
  instead of one per file.
- Index size is measured in the background after each commit instead of walking
  the index directory on the UI thread during startup.
- Heavy documents are hashed by streaming through BLAKE3 rather than reading the
  whole file a second time.
- Removed dead code: the unused `fast_walker` module, an uncompiled test file, a
  cache that was written but never read, and structured outputs that were
  debug-formatted and discarded.
- The welcome screen's shortcut and feature cards were extracted into
  `shortcut_and_feature_cards`, and the shortcut list now documents the
  double-click and `Esc` gestures rather than omitting them.
- `cargo clippy --all-targets` is clean under the configured `pedantic`, `nursery`,
  and `all` lint groups.

## [0.13.0] - 2026-06-15

### Added
- Pinned `kreuzberg` dependency to `=4.9.8` and `html-to-markdown-rs` to `3.5.7` to ensure stable compilation and resolve upstream type mismatch issues.

### Fixed
- Fixed all `cargo clippy` compiler warnings and errors under `-D warnings`.
- Resolved stack overflow risk by reducing large stack-allocated array buffers from 64KB to 16KB in file scanner and directory watcher.
- Eliminated redundant code structures, collapsed nested `if` statements, and simplified match patterns across the codebase.

### Changed
- Refactored `iced_ui` subscription event loop and hotkey registration to use idiomatic let-chains.
- Updated all other package dependencies to their latest safe/compatible versions.

## [0.2.0] - 2024-03-01

### Added
- Structured logging with tracing and log file rotation
- CLI `--version` flag
- Proper error handling instead of panics on startup
- CI test and clippy checks before build

### Fixed
- Replaced all `expect()`/`unwrap()` with proper error handling
- Standardized logging with tracing (replaced eprintln!/println!)
- Pinned litchi git dependency for reproducible builds
- NSIS uninstall hook now properly removes PATH entry

### Changed
- Updated version from 0.1.0 to 0.2.0
- Added tracing-appender for log rotation

## [0.1.0] - 2024-01-01

### Added
- Initial release
- Full-text search with Tantivy
- File metadata database with redb
- Iced-based UI
- Multiple file format parsers (PDF, DOCX, EPUB, etc.)
- File system watcher for live indexing
