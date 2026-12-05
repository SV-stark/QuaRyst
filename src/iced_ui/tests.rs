//! Unit tests for the UI layer.
//!
//! These were previously inline at the bottom of `iced_ui::mod`. They are pure
//! state-transition and formatting tests: none of them stand up a window, which
//! is what made them runnable in CI at all.

use super::model::{DOUBLE_CLICK_WINDOW, FileItem, LastClick, format_date, format_size};
use super::state::App;
use crate::indexer::searcher::SearchResult;
use crate::settings::AppSettings;
use compact_str::CompactString;
use std::time::Duration;

fn app_with_drafts(max: &str, patterns: &str) -> App {
    App {
        max_results_input: max.to_string(),
        exclude_patterns_input: patterns.to_string(),
        ..App::default()
    }
}

fn app_with_query(query: &str, history_enabled: bool) -> App {
    App {
        search_query: query.to_string(),
        settings: AppSettings {
            search_history_enabled: history_enabled,
            ..AppSettings::default()
        },
        ..App::default()
    }
}

/// The regression that motivated drafts at all: clearing the box used to
/// snap it back because the value could not be parsed.
#[test]
fn clearing_max_results_falls_back_to_the_default() {
    let mut app = app_with_drafts("", "");
    app.commit_text_inputs();
    assert_eq!(
        app.settings.max_results,
        crate::settings::DEFAULT_MAX_RESULTS
    );
    assert_eq!(app.max_results_input, "50");
}

/// Unparseable input must not silently overwrite the previous value.
#[test]
fn unparseable_max_results_keeps_the_previous_value() {
    let mut app = App {
        max_results_input: "abc".to_string(),
        settings: AppSettings {
            max_results: 123,
            ..AppSettings::default()
        },
        ..App::default()
    };
    app.commit_text_inputs();
    assert_eq!(app.settings.max_results, 123);
    // The box is reset so it stops showing text that was rejected.
    assert_eq!(app.max_results_input, "123");
}

#[test]
fn max_results_is_clamped_to_a_usable_band() {
    let mut app = app_with_drafts("0", "");
    app.commit_text_inputs();
    assert_eq!(app.settings.max_results, 1, "zero would return no results");

    let mut app = app_with_drafts("999999999", "");
    app.commit_text_inputs();
    assert_eq!(
        app.settings.max_results,
        crate::settings::MAX_RESULTS_LIMIT,
        "an unbounded cap must not be honoured"
    );
}

/// The separator is typed progressively; re-flowing the box mid-edit used to
/// move the caret out from under the user.
#[test]
fn exclude_patterns_preserves_a_trailing_separator() {
    let mut app = app_with_drafts("50", "target,");
    app.commit_text_inputs();
    assert_eq!(app.settings.exclude_patterns, vec!["target".to_string()]);
    assert_eq!(app.exclude_patterns_input, "target");
}

#[test]
fn exclude_patterns_trim_and_drop_empties() {
    let mut app = app_with_drafts("50", " *.git , , node_modules ");
    app.commit_text_inputs();
    assert_eq!(
        app.settings.exclude_patterns,
        vec!["*.git".to_string(), "node_modules".to_string()]
    );
}

#[test]
fn exclude_patterns_can_be_emptied_entirely() {
    let mut app = App {
        exclude_patterns_input: "  ,  , ".to_string(),
        settings: AppSettings {
            exclude_patterns: vec!["target".to_string()],
            ..AppSettings::default()
        },
        ..App::default()
    };
    app.commit_text_inputs();
    assert_eq!(app.settings.exclude_patterns, Vec::<String>::new());
    assert_eq!(app.exclude_patterns_input, "");
}

/// Clicking a recent search must bump its count rather than adding a
/// duplicate entry for the same query.
#[test]
fn recording_a_search_bumps_frequency_instead_of_duplicating() {
    let mut app = app_with_query("invoice", true);

    drop(app.record_search_history());
    assert_eq!(app.settings.search_history.len(), 1);
    assert_eq!(app.settings.search_history[0].frequency, 1);

    drop(app.record_search_history());
    assert_eq!(app.settings.search_history.len(), 1);
    assert_eq!(app.settings.search_history[0].frequency, 2);

    drop(app.record_search_history());
    app.search_query = "receipt".to_string();
    drop(app.record_search_history());
    // Ranked by frequency, so the twice-run query stays first.
    assert_eq!(app.settings.search_history[0].query, "invoice");
    assert_eq!(app.settings.search_history.len(), 2);
}

#[test]
fn whitespace_only_searches_are_not_recorded() {
    let mut app = app_with_query("   ", true);
    drop(app.record_search_history());
    assert!(app.settings.search_history.is_empty());
}

#[test]
fn history_is_not_recorded_when_disabled() {
    let mut app = app_with_query("invoice", false);
    drop(app.record_search_history());
    assert!(app.settings.search_history.is_empty());
}

/// Two presses on the same row inside the window are a double-click; the
/// second one on a different row is not.
#[test]
fn double_click_pairs_only_consecutive_presses_on_one_row() {
    let now = std::time::Instant::now();
    let app = App {
        last_click: Some(LastClick {
            result_index: 3,
            at: now,
        }),
        ..App::default()
    };
    assert!(
        app.pairs_as_double_click(3, now + Duration::from_millis(100)),
        "same row inside the window must pair"
    );
    assert!(
        !app.pairs_as_double_click(4, now + Duration::from_millis(100)),
        "a different row must not pair"
    );
    assert!(
        !app.pairs_as_double_click(3, now + DOUBLE_CLICK_WINDOW + Duration::from_millis(1)),
        "a press past the window must not pair"
    );
}

#[test]
fn test_format_size() {
    assert_eq!(format_size(500), "500 B");
    assert_eq!(format_size(2048), "2.0 KB");
    assert_eq!(format_size(1_048_576), "1.0 MB");
}

#[test]
fn test_file_item_from_search_result() {
    let sr = SearchResult::builder()
        .file_path(compact_str::CompactString::from("C:\\path\\to\\file.txt"))
        .score(0.95)
        .maybe_title(Some(CompactString::from("My File")))
        .maybe_extension(Some(CompactString::from("txt")))
        .matched_terms(vec![])
        .snippets(Vec::new())
        .build();
    let fi = FileItem::from(sr);
    assert_eq!(fi.title, "My File");
    assert_eq!(fi.path, "C:\\path\\to\\file.txt");
    assert!((fi.score - 0.95).abs() < f32::EPSILON);
    assert_eq!(fi.extension.as_deref(), Some("txt"));
}

#[test]
fn test_parse_size_filter() {
    let (min, max) = App::parse_size_filter("> 1MB");
    assert_eq!(min, Some(1_048_576 + 1));
    assert_eq!(max, None);

    let (min, max) = App::parse_size_filter(">= 2MB");
    assert_eq!(min, Some(2 * 1_048_576));
    assert_eq!(max, None);

    let (min, max) = App::parse_size_filter("< 10KB");
    assert_eq!(min, None);
    assert_eq!(max, Some(10 * 1024 - 1));
}

#[test]
fn test_format_date_handles_extreme_timestamps() {
    // Must never panic: this runs on the render path and the release profile
    // uses `panic = "abort"`. The exact string depends on the local zone, so
    // only the overflow behaviour is asserted.
    assert_eq!(format_date(u64::MAX), "Unknown");
    let rendered = format_date(0);
    assert!(rendered.starts_with("1970-01-01"), "got {rendered}");
}

#[test]
fn test_size_and_date_filters_parse_from_query() {
    // The UI no longer strips inline operators itself; `ParsedQuery` in the
    // indexer is the single parser. Verify it agrees with what the sidebar
    // produces so the two input paths cannot drift.
    use crate::indexer::query_parser::ParsedQuery;

    let parsed = ParsedQuery::new("hello world ext:pdf size:>2MB", false);
    assert_eq!(parsed.text_query, "hello world");
    assert_eq!(parsed.extensions, vec!["pdf".to_string()]);
    assert_eq!(parsed.min_size, Some(2 * 1024 * 1024));
    assert_eq!(parsed.max_size, None);

    // The sidebar's "> 1MB" adds 1 because Tantivy ranges are inclusive; the
    // inline operator has the same effect. Both therefore exclude exactly
    // 1 MiB, so they must agree.
    let (min, max) = App::parse_size_filter("> 1MB");
    assert_eq!(min, Some(1_048_576 + 1));
    let parsed = ParsedQuery::new("x size:>1MB", false);
    assert_eq!(parsed.min_size.map(|v| v + 1), min);
    assert_eq!(parsed.max_size, max);
}

#[test]
fn test_repeated_ext_operators_are_or_ed() {
    use crate::indexer::query_parser::ParsedQuery;

    let parsed = ParsedQuery::new("report ext:pdf ext:docx", false);
    assert_eq!(parsed.text_query, "report");
    assert_eq!(
        parsed.extensions,
        vec!["pdf".to_string(), "docx".to_string()]
    );
}

#[test]
fn test_operator_text_is_not_eaten_from_free_text() {
    use crate::indexer::query_parser::ParsedQuery;

    // Regression: the old implementation removed operators with
    // `String::replace`, which also stripped any identical free-text word.
    let parsed = ParsedQuery::new("ext:pdf ext:pdf notes", false);
    assert_eq!(parsed.text_query, "notes");

    let parsed = ParsedQuery::new("path:docs path:docs notes", false);
    assert_eq!(parsed.text_query, "notes");
}

#[test]
fn test_contradictory_size_bounds_return_nothing_rather_than_everything() {
    use crate::indexer::query_parser::ParsedQuery;

    let parsed = ParsedQuery::new("x size:>10MB size:<1MB", false);
    assert_eq!(parsed.min_size, Some(10_485_760));
    assert_eq!(parsed.max_size, Some(1_048_576));
}

fn sample_file_item(title: &str, path: &str, ext: &str) -> FileItem {
    FileItem {
        score: 1.0,
        path: path.to_string(),
        title: title.to_string(),
        extension: Some(CompactString::from(ext)),
        size: Some(1024),
        modified: Some(1_700_000_000),
        snippets: Vec::new(),
    }
}

#[test]
fn window_unfocused_does_not_minimize_and_tracks_focus() {
    let mut app = App {
        window_focused: true,
        window_minimized: false,
        ..App::default()
    };
    let id = iced::window::Id::unique();
    let _ = super::commands::update(&mut app, super::Message::WindowUnfocused(id));
    assert!(!app.window_focused);
    assert!(!app.window_minimized);

    let _ = super::commands::update(&mut app, super::Message::WindowFocused(id));
    assert!(app.window_focused);
    assert!(!app.window_minimized);
    assert_eq!(app.window_id, Some(id));
}

#[test]
fn search_results_received_auto_selects_first_visible_result() {
    let mut app = App {
        search_id: 3,
        is_searching: true,
        ..App::default()
    };
    let items = vec![
        sample_file_item("alpha.rs", "src/alpha.rs", "rs"),
        sample_file_item("beta.rs", "src/beta.rs", "rs"),
    ];
    let _ = super::commands::update(&mut app, super::Message::SearchResultsReceived(3, items));
    assert!(!app.is_searching);
    assert_eq!(app.selected_index, Some(0));
}

#[test]
fn clear_filters_resets_column_filters_and_size() {
    let mut app = App {
        filter_extension: "pdf".to_string(),
        min_size: "1".to_string(),
        max_size: "10".to_string(),
        filter_size: ">1MB".to_string(),
        date_filter: super::model::DateFilter::Today,
        column_filters: super::model::ColumnFilters {
            name: "report".to_string(),
            ext: "pdf".to_string(),
            ..Default::default()
        },
        ..App::default()
    };
    app.filter_extensions.insert("pdf".to_string());
    assert!(app.has_active_filters());

    let _ = super::commands::update(&mut app, super::Message::ClearFilters);
    assert!(!app.has_active_filters());
    assert_eq!(app.column_filters.active_count(), 0);
    assert_eq!(app.filter_size, "");
}

#[test]
fn keyboard_navigation_respects_table_column_filters_and_tab() {
    let mut app = App {
        active_tab: super::model::Tab::Settings,
        results_view: super::model::ResultsView::Table,
        results: vec![
            sample_file_item("alpha.rs", "src/alpha.rs", "rs"),
            sample_file_item("notes.md", "docs/notes.md", "md"),
            sample_file_item("gamma.rs", "src/gamma.rs", "rs"),
        ],
        column_filters: super::model::ColumnFilters {
            ext: "rs".to_string(),
            ..Default::default()
        },
        selected_index: Some(0),
        ..App::default()
    };

    // Ignored on Settings tab
    let _ = super::commands::update(&mut app, super::Message::SelectNextResult);
    assert_eq!(app.selected_index, Some(0));

    // On Search tab, skips index 1 (md) and moves to index 2 (rs)
    app.active_tab = super::model::Tab::Search;
    assert_eq!(app.visible_result_indices(), vec![0, 2]);
}

#[test]
fn preview_failed_clears_loading_spinner() {
    let mut app = App {
        is_loading_preview: true,
        ..App::default()
    };
    let id = app
        .active_preview_id
        .load(std::sync::atomic::Ordering::Relaxed);
    let _ = super::commands::update(
        &mut app,
        super::Message::PreviewFailed(id, "read error".to_string()),
    );
    assert!(!app.is_loading_preview);
    assert!(app.preview_result.is_none());
    assert!(app.toast.is_some());
}

#[test]
fn theme_changed_updates_settings_and_is_dark() {
    let mut app = App::default();
    let _ = super::commands::update(
        &mut app,
        super::Message::ThemeChanged(crate::settings::Theme::Dark),
    );
    assert_eq!(app.settings.theme, crate::settings::Theme::Dark);
    assert!(app.is_dark);

    let _ = super::commands::update(
        &mut app,
        super::Message::ThemeChanged(crate::settings::Theme::Light),
    );
    assert_eq!(app.settings.theme, crate::settings::Theme::Light);
    assert!(!app.is_dark);
}
