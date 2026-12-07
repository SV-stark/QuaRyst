use super::hotkey::parse_hotkey;
use super::{App, Message, Tab, theme};
use crate::iced_ui::icons::load_icon_size;
use iced::widget::{
    Scrollable, Space, TextInput, button, checkbox, column, container, progress_bar, row, text,
};
use iced::{Alignment, Element, Font, Length, Padding, font};

pub fn settings_view(app: &App) -> Element<'_, Message> {
    let mut top_banners = column![].spacing(8);

    if let Some(err) = &app.error {
        top_banners = top_banners.push(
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

    if let Some((toast_msg, seq)) = &app.toast {
        top_banners = top_banners.push(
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
            .padding(Padding::from([6, 12]))
            .style(theme::badge_container)
            .width(Length::Fill),
        );
    }

    let content = column![
        settings_tabs(app),
        top_banners,
        Space::new().height(Length::Fixed(20.0)),
        row![
            container(load_icon_size("settings", 24.0))
                .padding(10)
                .style(theme::accent_badge_container),
            column![
                text("Application Settings")
                    .size(theme::fs(24.0))
                    .font(Font {
                        weight: font::Weight::Bold,
                        ..Font::default()
                    }),
                text("Configure search preferences, indexed locations, and desktop options")
                    .size(theme::fs(13.0))
                    .style(theme::dim_text_style()),
            ]
            .spacing(2),
        ]
        .spacing(14)
        .align_y(Alignment::Center),
        Space::new().height(Length::Fixed(32.0)),
        container(settings_form(app))
            .width(Length::Fill)
            .max_width(820.0)
    ]
    .width(Length::Fill)
    .align_x(Alignment::Center);

    let scroll = Scrollable::new(content).direction(iced::widget::scrollable::Direction::Vertical(
        iced::widget::scrollable::Scrollbar::default(),
    ));

    container(scroll)
        .style(theme::main_content_container)
        .padding(Padding::new(32.0))
        .width(Length::Fill)
        .height(Length::Fill)
        .center_x(Length::Fill)
        .into()
}

fn settings_tabs(app: &App) -> Element<'_, Message> {
    row![
        button(
            row![
                load_icon_size("search", 14.0),
                text("Search View").size(theme::fs(13.0))
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .on_press(Message::TabChanged(Tab::Search))
        .padding(Padding::from([8, 16]))
        .style(theme::tab_button(false)),
        button(
            row![
                load_icon_size("settings", 14.0),
                text("Settings").size(theme::fs(13.0))
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .on_press(Message::TabChanged(Tab::Settings))
        .padding(Padding::from([8, 16]))
        .style(theme::tab_button(true)),
        Space::new().width(Length::Fill),
        // Direct theme switcher in settings header
        button(
            row![
                load_icon_size(if app.is_dark { "sun" } else { "moon" }, 14.0),
                text(if app.is_dark {
                    "Light Mode"
                } else {
                    "Dark Mode"
                })
                .size(theme::fs(12.0))
            ]
            .spacing(6)
            .align_y(Alignment::Center)
        )
        .on_press(Message::ToggleTheme)
        .padding(Padding::from([6, 12]))
        .style(theme::secondary_button()),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .into()
}

fn settings_form(app: &App) -> Element<'_, Message> {
    column![
        section_header("sliders", "Search Configuration"),
        container(search_settings_fields(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("folder", "Index Directories"),
        container(index_directories_section(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("gear", "System & Desktop Preferences"),
        container(system_integration_section(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("sun", "Appearance & Theme"),
        container(appearance_section(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("sliders", "Results & Interaction"),
        container(behavior_section(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("database", "Data Management"),
        container(data_management_section(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("info", "Privacy & Local Security"),
        container(privacy_security_section())
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(32.0)),
        section_header("refresh", "Updates"),
        container(updates_section(app))
            .padding(20)
            .style(theme::padded_card_container)
            .width(Length::Fill),
        Space::new().height(Length::Fixed(40.0)),
        container(
            row![
                button(
                    row![
                        load_icon_size("check", 16.0),
                        text("Save All Changes").size(theme::fs(15.0)).font(Font {
                            weight: font::Weight::Bold,
                            ..Font::default()
                        })
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                )
                .on_press(Message::SaveSettings)
                .padding(Padding::from([12, 28]))
                .style(theme::primary_button()),
                button(
                    row![
                        load_icon_size("refresh", 15.0),
                        text("Reset to Defaults").size(theme::fs(14.0)),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center)
                )
                .on_press(Message::ResetSettings)
                .padding(Padding::from([12, 20]))
                .style(theme::secondary_button()),
            ]
            .spacing(12)
            .align_y(Alignment::Center)
        )
        .width(Length::Fill)
        .align_x(Alignment::Center),
        Space::new().height(Length::Fixed(32.0)),
    ]
    .width(Length::Fill)
    .into()
}

fn section_header<'a>(icon: &'a str, title: &'a str) -> Element<'a, Message> {
    column![
        row![
            load_icon_size(icon, 18.0),
            text(title).size(theme::fs(18.0)).font(Font {
                weight: font::Weight::Bold,
                ..Font::default()
            }),
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        Space::new().height(Length::Fixed(8.0)),
    ]
    .into()
}

#[allow(clippy::too_many_lines)]
fn search_settings_fields(app: &App) -> Element<'_, Message> {
    column![
        row![
            column![
                text("Maximum Search Results").size(theme::fs(14.0)).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
                text("Limits total search results returned for performance")
                    .size(theme::fs(12.0))
                    .style(theme::dim_text_style()),
            ]
            .spacing(2)
            .width(Length::Fill),
            TextInput::new("100", &app.max_results_input)
                .padding(Padding::new(10.0))
                .size(theme::fs(14.0))
                .width(Length::Fixed(120.0))
                .on_input(Message::MaxResultsChanged)
                .on_submit(Message::CommitTextInputs)
                .style(theme::search_input())
        ]
        .spacing(12)
        .align_y(Alignment::Center),

        Space::new().height(Length::Fixed(16.0)),
        column![
            text("Exclude Patterns (comma separated)").size(theme::fs(14.0)).font(Font {
                weight: font::Weight::Bold,
                ..Font::default()
            }),
            text("Folder and file patterns to skip during indexing (e.g. *.git, target, node_modules)")
                .size(theme::fs(12.0))
                .style(theme::dim_text_style()),
        ]
        .spacing(2),
        Space::new().height(Length::Fixed(6.0)),
        TextInput::new(
            "*.git, target, node_modules",
            &app.exclude_patterns_input
        )
        .padding(Padding::new(12.0))
        .size(theme::fs(13.0))
        .on_input(Message::ExcludePatternsChanged)
        .on_submit(Message::CommitTextInputs)
        .style(theme::search_input()),

        Space::new().height(Length::Fixed(16.0)),
        column![
            text("Custom File Extensions").size(theme::fs(14.0)).font(Font {
                weight: font::Weight::Bold,
                ..Font::default()
            }),
            text("Additional file formats to index as plain text (comma separated)")
                .size(theme::fs(12.0))
                .style(theme::dim_text_style()),
        ]
        .spacing(2),
        Space::new().height(Length::Fixed(6.0)),
        TextInput::new("e.g. log, env, conf, sdp", &app.settings.custom_extensions)
            .padding(Padding::new(12.0))
            .size(theme::fs(13.0))
            .on_input(Message::CustomExtensionsChanged)
            .style(theme::search_input()),

        Space::new().height(Length::Fixed(16.0)),
        row![
            column![
                text("Global Search Hotkey").size(theme::fs(14.0)).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
                text("Keyboard shortcut to summon QuaRyst from anywhere")
                    .size(theme::fs(12.0))
                    .style(theme::dim_text_style()),
            ]
            .spacing(2)
            .width(Length::Fill),
            TextInput::new("Alt+Space", &app.settings.global_hotkey)
                .padding(Padding::new(10.0))
                .size(theme::fs(13.0))
                .width(Length::Fixed(200.0))
                .on_input(Message::GlobalHotkeyChanged)
                .on_submit(Message::CommitTextInputs)
                .style(theme::search_input())
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        if parse_hotkey(&app.settings.global_hotkey).is_none() {
            Element::from(
                text("Invalid hotkey format — use e.g. Alt+Space or Ctrl+Shift+K")
                    .size(theme::fs(11.5))
                    .style(theme::danger_text_style()),
            )
        } else if let Some(warning) = &app.hotkey_warning {
            Element::from(
                text(warning)
                    .size(theme::fs(11.5))
                    .style(theme::danger_text_style()),
            )
        } else {
            Element::from(Space::new().height(0))
        },
    ]
    .into()
}

fn index_directories_section(app: &App) -> Element<'_, Message> {
    let mut dirs_col = column![].spacing(10);

    if app.settings.index_dirs.is_empty() {
        dirs_col = dirs_col.push(
            container(
                text("No directories configured for indexing.")
                    .size(theme::fs(13.0))
                    .style(theme::dim_text_style()),
            )
            .padding(16.0)
            .style(theme::hit_highlight_container)
            .width(Length::Fill),
        );
    } else {
        for (i, dir) in app.settings.index_dirs.iter().enumerate() {
            dirs_col = dirs_col.push(
                container(
                    row![
                        load_icon_size("folder-open", 16.0),
                        text(dir).size(theme::fs(13.0)).width(Length::Fill),
                        button(load_icon_size("trash", 15.0))
                            .on_press(Message::RemoveFolder(i))
                            .padding(Padding::new(6.0))
                            .style(theme::ghost_button())
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                )
                .style(theme::badge_container)
                .padding(Padding::new(10.0))
                .width(Length::Fill),
            );
        }
    }

    column![
        dirs_col,
        Space::new().height(Length::Fixed(8.0)),
        button(
            row![
                load_icon_size("plus", 14.0),
                text("Add Directory to Index").size(theme::fs(13.0))
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .on_press(Message::AddFolder)
        .padding(Padding::from([8, 16]))
        .style(theme::secondary_button())
    ]
    .spacing(8)
    .into()
}

fn system_integration_section(app: &App) -> Element<'_, Message> {
    column![
        checkbox(app.settings.minimize_to_tray)
            .label("Minimize to system tray on window close")
            .on_toggle(Message::ToggleMinimizeToTray)
            .size(theme::fs(18.0))
            .text_size(13),
        checkbox(app.settings.auto_start_on_boot)
            .label("Start QuaRyst automatically when system starts")
            .on_toggle(Message::ToggleAutoStart)
            .size(theme::fs(18.0))
            .text_size(13),
        checkbox(app.settings.context_menu_enabled)
            .label("Add 'Search with QuaRyst' to Windows right-click context menu")
            .on_toggle(Message::ToggleContextMenu)
            .size(theme::fs(18.0))
            .text_size(13),
        checkbox(app.settings.use_gitignore)
            .label("Respect .gitignore rules when scanning repository folders")
            .on_toggle(Message::ToggleGitignore)
            .size(theme::fs(18.0))
            .text_size(13),
        checkbox(app.settings.auto_index_on_startup)
            .label("Sync indexed folders automatically on startup")
            .on_toggle(Message::ToggleAutoIndexOnStartup)
            .size(theme::fs(18.0))
            .text_size(13),
    ]
    .spacing(14)
    .into()
}

fn appearance_section(app: &App) -> Element<'_, Message> {
    use crate::settings::Theme as AppTheme;

    let theme_opt = |t: AppTheme, label: &'static str| -> Element<'_, Message> {
        button(text(label).size(theme::fs(13.0)))
            .on_press(Message::ThemeChanged(t))
            .padding(Padding::from([6, 14]))
            .style(theme::selectable_button(app.settings.theme == t))
            .into()
    };

    column![
        row![
            column![
                text("Color Theme").size(theme::fs(14.0)).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
                text("Follow system appearance or force Light / Dark mode")
                    .size(theme::fs(12.0))
                    .style(theme::dim_text_style()),
            ]
            .spacing(2)
            .width(Length::Fill),
            row![
                theme_opt(AppTheme::Auto, "System"),
                theme_opt(AppTheme::Light, "Light"),
                theme_opt(AppTheme::Dark, "Dark"),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        font_size_row(app),
    ]
    .spacing(14)
    .into()
}

/// Font size picker.
///
/// `ThemeChanged` and `FontSizeChanged` existed as message variants but nothing
/// ever emitted them, so `settings.font_size` was persisted but never applied.
fn font_size_row(app: &App) -> Element<'_, Message> {
    use crate::settings::FontSize;

    let option = |size: FontSize, label: &'static str| -> Element<'_, Message> {
        button(text(label).size(theme::fs(13.0)))
            .on_press(Message::FontSizeChanged(size))
            .padding(Padding::from([6, 14]))
            .style(theme::selectable_button(app.settings.font_size == size))
            .into()
    };

    row![
        column![
            text("Interface Font Size")
                .size(theme::fs(14.0))
                .font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
            text("Applies to the search box, result rows, and settings panes")
                .size(theme::fs(12.0))
                .style(theme::dim_text_style()),
        ]
        .spacing(2)
        .width(Length::Fill),
        row![
            option(FontSize::Small, "Small"),
            option(FontSize::Medium, "Medium"),
            option(FontSize::Large, "Large"),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    ]
    .spacing(12)
    .align_y(Alignment::Center)
    .into()
}

fn behavior_section(app: &App) -> Element<'_, Message> {
    use crate::settings::DoubleClickAction;

    let option = |action: DoubleClickAction, label: &'static str| -> Element<'_, Message> {
        button(text(label).size(theme::fs(13.0)))
            .on_press(Message::DoubleClickActionChanged(action))
            .padding(Padding::from([6, 14]))
            .style(theme::selectable_button(
                app.settings.double_click_action == action,
            ))
            .into()
    };

    column![
        row![
            column![
                text("Double-Click a Result")
                    .size(theme::fs(14.0))
                    .font(Font {
                        weight: font::Weight::Bold,
                        ..Font::default()
                    }),
                text("What happens when you double-click a row in the results list")
                    .size(theme::fs(12.0))
                    .style(theme::dim_text_style()),
            ]
            .spacing(2)
            .width(Length::Fill),
            row![
                option(DoubleClickAction::OpenFile, "Open"),
                option(DoubleClickAction::ShowInFolder, "Show in folder"),
                option(DoubleClickAction::Preview, "Preview only"),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
        checkbox(app.settings.show_preview_panel)
            .label("Show a preview pane for the selected result")
            .on_toggle(Message::TogglePreviewPanel)
            .size(theme::fs(18.0))
            .text_size(13),
        checkbox(app.settings.search_history_enabled)
            .label("Remember searches and show recent ones on the start screen")
            .on_toggle(Message::ToggleSearchHistory)
            .size(theme::fs(18.0))
            .text_size(13),
        checkbox(app.settings.filename_index_enabled)
            .label("Build a filename-only index (enables File mode; takes effect on restart)")
            .on_toggle(Message::ToggleFilenameIndex)
            .size(theme::fs(18.0))
            .text_size(13),
    ]
    .spacing(14)
    .into()
}

fn data_management_section(app: &App) -> Element<'_, Message> {
    let action_area: Element<'_, Message> = app.rebuild_progress.map_or_else(
        || {
            if app.confirm_rebuild {
                row![
                    text("This clears and rescans all indexed folders. Continue?")
                        .size(theme::fs(12.5))
                        .style(theme::danger_text_style()),
                    Space::new().width(Length::Fill),
                    button(text("Confirm Rebuild").size(theme::fs(12.5)))
                        .on_press(Message::RebuildIndex)
                        .padding(Padding::from([6, 14]))
                        .style(theme::primary_button()),
                    button(text("Cancel").size(theme::fs(12.5)))
                        .on_press(Message::CancelRebuildConfirm)
                        .padding(Padding::from([6, 14]))
                        .style(theme::ghost_button()),
                ]
                .spacing(8)
                .align_y(Alignment::Center)
                .into()
            } else {
                button(
                    row![
                        load_icon_size("database", 14.0),
                        text("Rebuild Search Index").size(theme::fs(13.0))
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .on_press(Message::RequestRebuildIndex)
                .padding(Padding::from([8, 18]))
                .style(theme::secondary_button())
                .into()
            }
        },
        |p| {
            column![
                row![
                    container(progress_bar(0.0..=1.0, p)).width(Length::Fixed(180.0)),
                    text(app.rebuild_status.as_deref().unwrap_or("Indexing..."))
                        .size(theme::fs(12.0))
                        .style(theme::muted_text_style()),
                    Space::new().width(Length::Fill),
                    button(text("Cancel").size(theme::fs(12.0)))
                        .on_press(Message::CancelIndexing)
                        .padding(Padding::from([6, 14]))
                        .style(theme::secondary_button()),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            ]
            .into()
        },
    );

    column![
        text("Force Complete Index Rebuild")
            .size(theme::fs(14.0))
            .font(Font { weight: font::Weight::Bold, ..Font::default() }),
        text("Clears all cached search index data and performs a fresh scan across all configured directories.")
            .size(theme::fs(12.0))
            .style(theme::dim_text_style()),
        Space::new().height(Length::Fixed(10.0)),
        action_area,
    ]
    .spacing(6)
    .into()
}

fn privacy_security_section() -> Element<'static, Message> {
    let app_dir_str = crate::get_app_data_dir().map_or_else(
        |_| "Unknown".to_string(),
        |p| p.to_string_lossy().to_string(),
    );

    column![
        row![
            load_icon_size("check", 16.0),
            text("QuaRyst operates 100% locally. Zero data or search queries ever leave your machine.")
                .size(theme::fs(13.0))
                .style(theme::muted_text_style()),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        Space::new().height(Length::Fixed(8.0)),
        container(
            column![
                row![
                    text("Local App Data Path: ").size(theme::fs(12.0)).font(Font { weight: font::Weight::Bold, ..Font::default() }),
                    text(app_dir_str.clone()).size(theme::fs(12.0)).font(Font::MONOSPACE),
                ].spacing(8),
                row![
                    text("Tantivy Search Index: ").size(theme::fs(12.0)).font(Font { weight: font::Weight::Bold, ..Font::default() }),
                    text(format!("{app_dir_str}/index")).size(theme::fs(12.0)).font(Font::MONOSPACE),
                ].spacing(8),
                row![
                    text("Redb KV Store: ").size(theme::fs(12.0)).font(Font { weight: font::Weight::Bold, ..Font::default() }),
                    text(format!("{app_dir_str}/metadata.redb")).size(theme::fs(12.0)).font(Font::MONOSPACE),
                ].spacing(8),
            ].spacing(6)
        )
        .padding(14)
        .style(theme::badge_container)
        .width(Length::Fill),
        Space::new().height(Length::Fixed(8.0)),
        button(
            row![
                load_icon_size("folder-open", 14.0),
                text("Open Data Folder").size(theme::fs(12.5))
            ]
            .spacing(8)
            .align_y(Alignment::Center)
        )
        .on_press(Message::OpenFile(app_dir_str))
        .padding(Padding::from([7, 14]))
        .style(theme::secondary_button()),
    ]
    .spacing(6)
    .into()
}

/// Update preferences and a manual trigger.
///
/// The startup check used to fire unconditionally, so the app made a network
/// request before the user did anything, even though the README and the panel
/// above promise zero network calls. It is now opt-in and this pane is the only
/// place that can turn it on.
fn updates_section(app: &App) -> Element<'_, Message> {
    let status: Element<'_, Message> = app.update_available.as_ref().map_or_else(
        || -> Element<'_, Message> {
            text(format!("Current version: v{}", env!("CARGO_PKG_VERSION")))
                .size(theme::fs(12.5))
                .style(theme::dim_text_style())
                .into()
        },
        |latest| -> Element<'_, Message> {
            container(
                row![
                    load_icon_size("download", 14.0),
                    text(format!("Version {latest} is available.")).size(theme::fs(12.5)),
                    Space::new().width(Length::Fill),
                    button(text("View Release").size(theme::fs(12.0)))
                        .on_press(Message::OpenReleasesPage)
                        .padding(Padding::from([4, 10]))
                        .style(theme::primary_button()),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding(Padding::from([8, 12]))
            .style(theme::warning_banner)
            .width(Length::Fill)
            .into()
        },
    );

    column![
        checkbox(app.settings.check_updates_on_startup)
            .label("Check for updates when QuaRyst starts")
            .on_toggle(Message::ToggleCheckUpdatesOnStartup)
            .size(theme::fs(18.0))
            .text_size(13),
        text(
            "Queries github.com for the latest release. This is the only network \
             request QuaRyst ever makes, and it stays off until you enable it here."
        )
        .size(theme::fs(12.0))
        .style(theme::dim_text_style()),
        Space::new().height(Length::Fixed(6.0)),
        status,
        Space::new().height(Length::Fixed(6.0)),
        button(
            row![
                load_icon_size("refresh", 14.0),
                text("Check Now").size(theme::fs(13.0)),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .on_press(Message::CheckForUpdates)
        .padding(Padding::from([8, 18]))
        .style(theme::secondary_button()),
    ]
    .spacing(8)
    .into()
}
