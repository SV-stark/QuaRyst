# OCR Integration Guide

## Status: OCR is not bundled

QuaRyst extracts text **without OCR**. The parser pipeline is pure Rust and has
no Tesseract, Kreuzberg, or `pdfium` dependency, so it cannot read text from
scanned/image-only PDFs or standalone images. The previous version of this
document described the retired `kreuzberg` plugin registry; that crate is no
longer a dependency and the instructions no longer applied to this codebase.

The "Enable OCR for scanned documents" checkbox was removed from Settings
because it never had an effect. `AppSettings::enable_ocr` is still deserialized
from older `settings.json` files so upgrades keep working, but it is ignored.

## How parsing works today

All routing lives in [`src/parsers/mod.rs`](../src/parsers/mod.rs):

1. `parse_file` / `parse_file_with_hash` is the entry point used by the scanner,
   the preview pane, and the MCP tools.
2. Plain text and source code take a fast path (`parse_plaintext`).
3. Everything else goes through `parse_file_sync`, which dispatches on the file
   extension to a native extractor:
   - PDF: `unpdf` (embedded text layer only)
   - DOCX/XLSX/PPTX/ODF/EPUB: `zip` + XML handling
   - RTF, legacy `.doc`/`.xls`/`.ppt`: built-in parsers
4. The result is a `ParsedDocument { path, content, title, .. }` plus a BLAKE3
   content hash.

Run `cargo doc --open` for the precise signatures in `src/parsers`.

## Adding a real OCR backend

There is no registry to plug into, so integration means adding a step to the
native pipeline. The smallest honest implementation is:

1. **Detect empty extraction.** After a PDF/image parse returns an empty or
   whitespace-only `content`, treat it as "needs OCR".
2. **Add an OCR implementation.** Keep the engine out of the default build
   unless you accept the binary-size cost. Tesseract bindings require a native
   `tesseract` install; a Rust-only alternative is a small inference wrapper
   such as `ocrs`. Gate it behind the existing `ocr` Cargo feature:

   ```toml
   [features]
   ocr = ["dep:ocrs"]
   ```

3. **Call it from `parse_file_sync`.** Render the page/image to an RGB buffer
   (for PDFs, `unpdf` can expose page content; otherwise rasterize first) and
   append the recognised text to `content`.
4. **Re-expose the setting.** Only after the backend exists should the
   `enable_ocr` checkbox return to `src/iced_ui/settings.rs`, and the flag
   should be threaded through `parse_file_with_hash` (it already takes an
   `_enable_ocr` parameter reserved for this).

### Constraints to respect

- **Do not block the UI.** Parsing already runs on `tokio::task::spawn_blocking`;
  keep OCR there or in Rayon.
- **Do not silently download models.** The app promises no network calls beyond
  the opt-in update check. Ship language data or ask the user to install it.
- **Keep failure non-fatal.** An OCR failure should fall back to an empty
  document, not fail the whole scan.
- **Budget the size.** `pdfium.dll` (5.8 MB) was removed from the installer
  precisely because it was unused; any OCR engine must justify its footprint.

## Fonts and images

Standalone images (`.png`, `.jpg`, `.tif`) are not in the default extension
list. If you add OCR, also add their extensions to `COMMON_EXTENSIONS` in
`src/settings.rs` and to the parser dispatch table.
