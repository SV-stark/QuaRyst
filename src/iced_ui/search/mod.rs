//! The search screen.
//!
//! This module is the shell: top navigation, the corruption/error banners, the
//! three-column layout, and the status bar. The panels it arranges live in
//! sibling modules:
//!
//! - `filters` — sidebar filter sections and the active-filter chips
//! - `results` — the result list and its empty states
//! - `preview` — the right-hand document preview
//! - `welcome` — the start screen shown when the query is empty
//! - `context_menu` — the right-click overlay
//! - `snippet` — snippet rendering, shared by `results` and `preview`
//!
//! Only the panel entry points are `pub(super)`. They are an implementation
//! detail of this screen; the sole public item is [`search_view`], which
//! `super::view` calls.

mod context_menu;
mod filters;
mod preview;
mod results;
mod snippet;
mod welcome;

use super::{App, Message, SearchMode, Tab, theme};
use crate::iced_ui::icons::load_icon_size;
use context_menu::context_menu_overlay;
use filters::{collapsed_sidebar, filter_chips, left_sidebar};
use iced::widget::{
    Space, TextInput, button, column, container, mouse_area, row, stack, text, tooltip,
};
use iced::{Alignment, Element, Font, Length, Padding, font};
use preview::right_panel;
use results::results_panel;

pub fn search_view(app: &App) -> Element<'_, Message> {
    let mut col = column![top_navigation(app), shadcn_iced::separator::separator()];

    if let Some(state) = &app.state
        && state.db_corrupted
        && !app.db_corrupted_dismissed
    {
        col = col.push(
            container(
                row![
                    load_icon_size("warning", 16.0),
                    text(" Metadata database was corrupted and has been reset. Full re-index recommended.")
                        .size(theme::fs(13.0))
                        .style(theme::danger_text_style()),
                    Space::new().width(Length::Fill),
                    button(text("Dismiss").size(theme::fs(12.0)))
                        .on_press(Message::DismissError)
                        .padding(Padding::from([4, 8]))
                        .style(theme::ghost_button())
                ]
                .align_y(Alignment::Center)
                .spacing(8)
            )
            .padding(10)
            .style(theme::warning_banner)
            .width(Length::Fill)
        );
    }

    if let Some(err) = &app.error {
        col = col.push(
            container(
                row![
                    load_icon_size("warning", 16.0),
                    text(format!("Error: {err}"))
                        .size(theme::fs(13.0))
                        .style(theme::danger_text_style()),
                    Space::new().width(Length::Fill),
                    button(text("Dismiss").size(theme::fs(12.0)))
                        .on_press(Message::DismissError)
                        .padding(Padding::from([4, 8]))
                        .style(theme::ghost_button())
                ]
                .align_y(Alignment::Center)
                .spacing(8),
            )
            .padding(10)
            .style(theme::error_banner)
            .width(Length::Fill),
        );
    }

    if let Some(err) = &app.search_error {
        col = col.push(
            container(
                row![
                    load_icon_size("warning", 16.0),
                    text(format!("Error: {err}"))
                        .size(theme::fs(13.0))
                        .style(theme::danger_text_style()),
                    Space::new().width(Length::Fill),
                    button(text("Dismiss").size(theme::fs(12.0)))
                        .on_press(Message::DismissError)
                        .padding(Padding::from([4, 8]))
                        .style(theme::ghost_button())
                ]
                .align_y(Alignment::Center)
                .spacing(8),
            )
            .padding(10)
            .style(theme::error_banner)
            .width(Length::Fill),
        );
    }

    col = col
        .push(main_layout(app))
        .push(shadcn_iced::separator::separator());

    if let Some((toast_msg, seq)) = &app.toast {
        col = col.push(
            container(
                row![
                    load_icon_size("info", 14.0),
                    text(toast_msg).size(theme::fs(12.0)),
                    Space::new().width(Length::Fill),
                    button(load_icon_size("x", 12.0))
                        .on_press(Message::DismissToast(*seq))
                        .padding(Padding::from([2, 6]))
                        .style(theme::ghost_button())
                ]
                .align_y(Alignment::Center)
                .spacing(8),
            )
            .padding(Padding::from([6, 18]))
            .style(theme::header_container)
            .width(Length::Fill),
        );
    }

    col.push(status_bar(app))
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

#[allow(clippy::too_many_lines)]
fn top_navigation(app: &App) -> Element<'_, Message> {
    let logo = row![
        container(load_icon_size("sparkles", 16.0))
            .padding(5)
            .style(theme::accent_badge_container),
        text("QuaRyst").size(theme::fs(16.0)).font(Font {
            weight: font::Weight::Bold,
            ..Font::default()
        }),
    ]
    .spacing(8)
    .align_y(Alignment::Center);

    let search_bar = container(
        row![
            load_icon_size("search", 16.0),
            Space::new().width(Length::Fixed(4.0)),
            TextInput::new(
                match app.search_mode {
                    SearchMode::FullText => "Search everything (text, documents, code)...",
                    SearchMode::Filename => "Search filenames...",
                },
                &app.search_query,
            )
            .id(crate::iced_ui::get_search_input_id())
            .on_input(Message::SearchQueryChanged)
            .on_submit(Message::SearchSubmitted)
            .padding(Padding {
                top: 8.0,
                bottom: 8.0,
                left: 6.0,
                right: 6.0,
            })
            .size(theme::fs(14.5))
            .style(theme::search_input())
            .width(Length::Fill),
            // Fixed-width clear slot prevents the input and toggles from shifting.
            container(if app.search_query.is_empty() {
                Element::from(
                    Space::new()
                        .width(Length::Fixed(24.0))
                        .height(Length::Fixed(24.0)),
                )
            } else {
                Element::from(
                    button(load_icon_size("x", 14.0))
                        .on_press(Message::SearchQueryChanged(String::new()))
                        .style(theme::ghost_button())
                        .padding(Padding::new(5.0)),
                )
            })
            .width(Length::Fixed(26.0))
            .align_x(Alignment::Center),
            // Segmented query-option pill (Case, Whole Word, Text/File mode)
            container(
                row![
                    // Case Match Toggle Button ("Aa")
                    tooltip(
                        button(text("Aa").size(theme::fs(12.0)).font(Font {
                            weight: font::Weight::Bold,
                            ..Font::default()
                        }))
                        .on_press(Message::ToggleCaseSensitive(!app.settings.case_sensitive))
                        .style(move |t, s| theme::nav_button(app.settings.case_sensitive)(t, s))
                        .padding(Padding::from([4, 7])),
                        container(text("Match Case").size(theme::fs(11.0)))
                            .padding(Padding::from([4, 8]))
                            .style(theme::badge_container),
                        tooltip::Position::Bottom,
                    ),
                    // Whole Word Toggle Button ("W")
                    tooltip(
                        button(text("W").size(theme::fs(12.0)).font(Font {
                            weight: font::Weight::Bold,
                            ..Font::default()
                        }))
                        .on_press(Message::ToggleWholeWord(!app.settings.whole_word))
                        .style(move |t, s| theme::nav_button(app.settings.whole_word)(t, s))
                        .padding(Padding::from([4, 7])),
                        container(text("Whole Word").size(theme::fs(11.0)))
                            .padding(Padding::from([4, 8]))
                            .style(theme::badge_container),
                        tooltip::Position::Bottom,
                    ),
                    // Search Mode Toggle Button
                    tooltip(
                        button(
                            row![
                                load_icon_size(
                                    match app.search_mode {
                                        SearchMode::FullText => "file-text",
                                        SearchMode::Filename => "file",
                                    },
                                    12.0
                                ),
                                text(match app.search_mode {
                                    SearchMode::FullText => "Text",
                                    SearchMode::Filename => "File",
                                })
                                .size(theme::fs(11.0))
                                .font(Font {
                                    weight: font::Weight::Bold,
                                    ..Font::default()
                                })
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center)
                        )
                        .on_press(Message::SearchModeChanged(match app.search_mode {
                            SearchMode::FullText => SearchMode::Filename,
                            SearchMode::Filename => SearchMode::FullText,
                        }))
                        .style(move |t, s| {
                            let active = matches!(app.search_mode, SearchMode::Filename);
                            theme::nav_button(active)(t, s)
                        })
                        .padding(Padding::from([4, 8])),
                        container(
                            text("Switch between Full Text and Filename search")
                                .size(theme::fs(11.0))
                        )
                        .padding(Padding::from([4, 8]))
                        .style(theme::badge_container),
                        tooltip::Position::Bottom,
                    ),
                    // Query Syntax Cheat-Sheet Toggle ("?")
                    tooltip(
                        button(text("?").size(theme::fs(12.0)).font(Font {
                            weight: font::Weight::Bold,
                            ..Font::default()
                        }))
                        .on_press(Message::ToggleSyntaxHelp)
                        .style(move |t, s| theme::nav_button(app.show_syntax_help)(t, s))
                        .padding(Padding::from([4, 7])),
                        container(text("Search Syntax Guide").size(theme::fs(11.0)))
                            .padding(Padding::from([4, 8]))
                            .style(theme::badge_container),
                        tooltip::Position::Bottom,
                    ),
                ]
                .spacing(2)
                .align_y(Alignment::Center)
            )
            .padding(Padding::new(2.0))
            .style(theme::badge_container),
            // Fixed-width action slot prevents layout jump between idle and searching states.
            container(if app.is_searching {
                Element::from(
                    container(
                        row![
                            iced_aw::Spinner::new()
                                .width(iced::Length::Fixed(14.0))
                                .height(iced::Length::Fixed(14.0)),
                            text("Searching")
                                .size(theme::fs(12.0))
                                .style(theme::dim_text_style()),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding(Padding::from([5, 10])),
                )
            } else {
                Element::from(
                    button(
                        row![
                            load_icon_size("arrow-right", 14.0),
                            text("Search").size(theme::fs(12.0)).font(Font {
                                weight: font::Weight::Bold,
                                ..Font::default()
                            })
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::SearchSubmitted)
                    .style(theme::search_button())
                    .padding(Padding::from([5, 12])),
                )
            })
            .width(Length::Fixed(94.0))
            .align_x(Alignment::End),
        ]
        .spacing(6)
        .padding(Padding::from([3, 10]))
        .align_y(Alignment::Center),
    )
    .style(theme::input_container)
    .width(Length::FillPortion(3))
    .max_width(850.0);

    let mut menu_items = row![].spacing(6).align_y(Alignment::Center);

    if let Some(ver) = &app.update_available {
        menu_items = menu_items.push(
            container(
                row![
                    button(
                        row![
                            load_icon_size("download", 13.0),
                            text(format!("v{ver}")).size(theme::fs(11.0)).font(Font {
                                weight: font::Weight::Bold,
                                ..Font::default()
                            }),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center)
                    )
                    .on_press(Message::OpenReleasesPage)
                    .style(theme::ghost_button())
                    .padding(Padding::from([4, 8])),
                    button(load_icon_size("x", 11.0))
                        .on_press(Message::DismissUpdate)
                        .style(theme::ghost_button())
                        .padding(Padding::from([4, 4])),
                ]
                .align_y(Alignment::Center),
            )
            .style(theme::accent_badge_container),
        );
    }

    menu_items = menu_items
        .push(tooltip(
            button(load_icon_size(
                if app.is_dark { "sun" } else { "moon" },
                18.0,
            ))
            .on_press(Message::ToggleTheme)
            .style(theme::ghost_button())
            .padding(10.0),
            container(text("Cycle Theme (System / Light / Dark)").size(theme::fs(11.0)))
                .padding(Padding::from([4, 8]))
                .style(theme::badge_container),
            tooltip::Position::Bottom,
        ))
        .push(tooltip(
            button(load_icon_size("settings", 18.0))
                .on_press(Message::TabChanged(Tab::Settings))
                .style(theme::ghost_button())
                .padding(10.0),
            container(text("Settings").size(theme::fs(11.0)))
                .padding(Padding::from([4, 8]))
                .style(theme::badge_container),
            tooltip::Position::Bottom,
        ));

    container(
        row![
            logo,
            Space::new().width(Length::Fill),
            search_bar,
            Space::new().width(Length::Fill),
            menu_items,
        ]
        .padding(Padding {
            top: 8.0,
            bottom: 8.0,
            left: 16.0,
            right: 16.0,
        })
        .align_y(Alignment::Center),
    )
    .style(theme::header_container)
    .width(Length::Fill)
    .into()
}

fn main_layout(app: &App) -> Element<'_, Message> {
    let sidebar = if app.sidebar_collapsed {
        collapsed_sidebar(app)
    } else {
        left_sidebar(app)
    };

    let body = row![
        sidebar,
        shadcn_iced::separator::vertical_separator(),
        column![
            filter_chips(app),
            if app.has_active_filters() {
                Element::from(shadcn_iced::separator::separator())
            } else {
                Element::from(Space::new().height(0))
            },
            if app.settings.show_preview_panel {
                row![
                    container(results_panel(app)).width(Length::FillPortion(1)),
                    shadcn_iced::separator::vertical_separator(),
                    container(right_panel(app))
                        .style(theme::main_content_container)
                        .width(Length::FillPortion(1)),
                ]
                .height(Length::Fill)
            } else {
                row![container(results_panel(app)).width(Length::Fill)].height(Length::Fill)
            }
        ]
        .width(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill);

    // Float the context menu or syntax cheat-sheet above the main layout.
    let mut body: Element<'_, Message> = body.into();
    if app.show_syntax_help {
        body = stack![body, syntax_help_overlay()].into();
    }
    if let Some(menu_state) = &app.context_menu {
        let menu = context_menu_overlay(menu_state);
        body = stack![body, menu].into();
    }

    // Clicking anywhere outside an open menu dismisses it.
    mouse_area(body).on_press(Message::HideContextMenu).into()
}

fn syntax_help_overlay() -> Element<'static, Message> {
    let rows = [
        ("ext:pdf,rs", "Filter by extension(s)"),
        ("size:>10mb  size:1mb~5mb", "Filter by file size"),
        (
            "modified:week  modified:>2026-01-01",
            "Filter by modified date",
        ),
        ("path:finance", "Match folder or path segment"),
        ("\"exact phrase\"~3", "Exact phrase or word proximity"),
        ("/regex/", "Regular expression match"),
        ("report~", "Fuzzy spelling match"),
        ("-draft", "Exclude matching term"),
        ("F3 / Shift+F3", "Jump next / previous match in preview"),
    ];

    let mut list = column![
        row![
            text("Search Syntax & Shortcuts")
                .size(theme::fs(13.0))
                .font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
            Space::new().width(Length::Fill),
            button(load_icon_size("x", 13.0))
                .on_press(Message::ToggleSyntaxHelp)
                .style(theme::ghost_button())
                .padding(Padding::new(4.0)),
        ]
        .align_y(Alignment::Center),
        shadcn_iced::separator::separator(),
    ]
    .spacing(6);

    for (syntax, desc) in rows {
        list = list.push(
            row![
                container(text(syntax).font(Font::MONOSPACE).size(theme::fs(11.0)))
                    .padding(Padding::from([2, 6]))
                    .style(theme::badge_container)
                    .width(Length::Fixed(230.0)),
                text(desc)
                    .size(theme::fs(11.5))
                    .style(theme::muted_text_style()),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        );
    }

    container(
        container(list)
            .padding(Padding::new(14.0))
            .width(Length::Fixed(470.0))
            .style(theme::padded_card_container),
    )
    .padding(Padding {
        top: 8.0,
        right: 24.0,
        ..Padding::default()
    })
    .width(Length::Fill)
    .align_x(Alignment::End)
    .into()
}

fn status_bar(app: &App) -> Element<'_, Message> {
    let mut status_row = row![
        container(
            row![
                load_icon_size("database", 12.0),
                text(format!("{} files indexed", app.files_indexed)).size(theme::fs(11.0)),
            ]
            .spacing(6)
            .align_y(Alignment::Center)
        ),
        Space::new().width(Length::Fixed(16.0)),
        text(&app.index_size)
            .size(theme::fs(11.0))
            .style(theme::dim_text_style()),
        Space::new().width(Length::Fill),
    ];

    if !app.results.is_empty() {
        status_row = status_row.push(
            row![
                text(format!("{} results found", app.results.len()))
                    .size(theme::fs(11.0))
                    .style(theme::dim_text_style()),
                Space::new().width(Length::Fixed(12.0)),
                text("Export:")
                    .size(theme::fs(11.0))
                    .style(theme::dim_text_style()),
                button(text("CSV").size(theme::fs(10.0)).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }))
                .on_press(Message::ExportResults("csv".to_string()))
                .style(theme::secondary_button())
                .padding(Padding::from([2, 8])),
                button(text("JSON").size(theme::fs(10.0)).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }))
                .on_press(Message::ExportResults("json".to_string()))
                .style(theme::secondary_button())
                .padding(Padding::from([2, 8])),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        );
        status_row = status_row.push(Space::new().width(Length::Fixed(16.0)));
    }

    if let Some(p) = app.rebuild_progress {
        status_row = status_row.push(
            container(iced::widget::progress_bar(0.0..=1.0, p).girth(6.0))
                .width(Length::Fixed(100.0)),
        );
        status_row = status_row.push(Space::new().width(Length::Fixed(8.0)));

        if let Some(eta) = app.rebuild_eta {
            let eta_str = if eta >= 3600 {
                format!("ETA: {}h {}m", eta / 3600, (eta % 3600) / 60)
            } else if eta >= 60 {
                format!("ETA: {}m {}s", eta / 60, eta % 60)
            } else {
                format!("ETA: {eta}s")
            };
            status_row = status_row.push(text(eta_str).size(theme::fs(11.0)));
            status_row = status_row.push(Space::new().width(Length::Fixed(8.0)));
        }
    }

    if let Some(status) = &app.rebuild_status {
        status_row = status_row.push(text(status).size(theme::fs(11.0)));
    }

    if app.rebuild_progress.is_some() {
        status_row = status_row.push(Space::new().width(Length::Fixed(8.0)));
        status_row = status_row.push(
            button(text("Cancel").size(theme::fs(10.0)))
                .on_press(Message::CancelIndexing)
                .style(theme::secondary_button())
                .padding(Padding::from([2, 8])),
        );
    }

    container(status_row.align_y(Alignment::Center).padding(Padding {
        top: 6.0,
        bottom: 6.0,
        left: 18.0,
        right: 18.0,
    }))
    .style(theme::top_bar_container)
    .width(Length::Fill)
    .into()
}
