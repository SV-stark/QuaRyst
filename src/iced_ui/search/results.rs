//! The results list and its per-row rendering.
//!
//! The empty state (`no_results_view`) lives here too: deciding what the panel
//! shows is inseparable from building it.

use super::super::model::{ColumnFilterField, ResultsView, SortBy, get_results_scrollable_id};
use super::super::{App, FileItem, Message, SearchMode, Tab, theme};
use super::snippet::parse_snippet;
use super::welcome::welcome_hero_view;
use crate::iced_ui::icons::load_icon_size;
use iced::widget::{
    Space, TextInput, button, column, container, mouse_area, row, scrollable, text,
};
use iced::{Alignment, Element, Font, Length, Padding, font};

#[allow(clippy::items_after_statements)]
#[allow(clippy::too_many_lines)]
pub(super) fn results_panel(app: &App) -> Element<'_, Message> {
    if app.results.is_empty() {
        if app.search_query.is_empty() {
            return welcome_hero_view(app);
        }
        return no_results_view(app);
    }

    let max_display = app.settings.results_per_page.clamp(25, 200);
    let is_table = app.results_view == ResultsView::Table;

    // Collect indices of results matching inline column filters (in Table mode).
    let visible_indices = app.visible_result_indices();

    let total_visible = visible_indices.len();
    let display_count = total_visible.min(max_display);

    // Virtual scrolling: in Table view rows have a fixed 32px height so
    // spacer math is exact; in Cards view rows have variable height (0–3
    // snippets), so we render the capped slice directly to prevent scroll jumps.
    let (start, end, item_height) = if is_table {
        let item_height = 32.0_f32;
        const VISIBLE_BUFFER: usize = 5;
        let viewport_height = (app.window_height - 180.0).max(240.0);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let visible_count =
            ((viewport_height / item_height) as usize + VISIBLE_BUFFER).min(display_count);
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let scroll_items = (app.scroll_offset / item_height) as usize;
        let start = scroll_items.min(display_count.saturating_sub(visible_count));
        let end = (start + visible_count).min(display_count);
        (start, end, item_height)
    } else {
        (0, display_count, 0.0_f32)
    };

    let view_header = container(
        row![
            text(format!(
                "{} {}",
                total_visible,
                if total_visible == 1 {
                    "match"
                } else {
                    "matches"
                }
            ))
            .size(theme::fs(12.0))
            .style(theme::muted_text_style()),
            Space::new().width(Length::Fill),
            container(
                row![
                    button(text("Cards").size(theme::fs(11.0)))
                        .on_press(Message::ResultsViewChanged(ResultsView::Cards))
                        .style(move |t, s| {
                            if is_table {
                                theme::ghost_button()(t, s)
                            } else {
                                theme::primary_button()(t, s)
                            }
                        })
                        .padding(Padding::from([3, 10])),
                    button(text("Table").size(theme::fs(11.0)))
                        .on_press(Message::ResultsViewChanged(ResultsView::Table))
                        .style(move |t, s| {
                            if is_table {
                                theme::primary_button()(t, s)
                            } else {
                                theme::ghost_button()(t, s)
                            }
                        })
                        .padding(Padding::from([3, 10])),
                ]
                .spacing(2)
                .align_y(Alignment::Center)
            )
            .padding(Padding::new(2.0))
            .style(theme::badge_container),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .padding(Padding::from([6, 12]))
    .width(Length::Fill);

    // Batch operations toolbar — shown when >1 result is selected.
    let batch_toolbar: Option<Element<Message>> = if app.selected_paths.len() > 1 {
        Some(
            container(
                row![
                    text(format!("{} selected", app.selected_paths.len()))
                        .size(theme::fs(12.0))
                        .style(theme::muted_text_style()),
                    Space::new().width(Length::Fill),
                    button(
                        row![
                            load_icon_size("copy", 14.0),
                            text("Copy Paths").size(theme::fs(11.0)),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::CopySelectedPaths)
                    .style(theme::ghost_button())
                    .padding(Padding::from([4, 8])),
                    button(
                        row![
                            load_icon_size("external-link", 14.0),
                            text("Open All").size(theme::fs(11.0)),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::OpenSelectedFiles)
                    .style(theme::ghost_button())
                    .padding(Padding::from([4, 8])),
                    button(
                        row![
                            load_icon_size("folder-open", 14.0),
                            text("Reveal All").size(theme::fs(11.0)),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .on_press(Message::RevealSelectedInFolder)
                    .style(theme::ghost_button())
                    .padding(Padding::from([4, 8])),
                    button(text("Clear").size(theme::fs(11.0)))
                        .on_press(Message::ClearSelection)
                        .style(theme::ghost_button())
                        .padding(Padding::from([4, 8])),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .padding(Padding::from([6, 12]))
            .style(theme::padded_card_container)
            .width(Length::Fill)
            .into(),
        )
    } else {
        None
    };
    // Top spacer for items above the visible range.
    let mut result_elements: Vec<Element<Message>> = Vec::new();
    if start > 0 {
        result_elements.push(
            Space::new()
                .height(Length::Fixed(start as f32 * item_height))
                .into(),
        );
    }

    for &i in visible_indices.iter().take(end).skip(start) {
        if let Some(res) = app.results.get(i) {
            if is_table {
                result_elements.push(table_row_view(
                    app.selected_index,
                    app.hovered_item_index,
                    &app.table_col_widths,
                    i,
                    res,
                ));
            } else {
                result_elements.push(result_item_view(
                    app.selected_index,
                    app.hovered_item_index,
                    &app.selected_paths,
                    i,
                    res,
                ));
            }
        }
    }

    // Bottom spacer for items below the visible range (Table view only).
    if is_table {
        let remaining = display_count.saturating_sub(end);
        if remaining > 0 {
            result_elements.push(
                Space::new()
                    .height(Length::Fixed(remaining as f32 * item_height))
                    .into(),
            );
        }
    }

    if total_visible > max_display {
        result_elements.push(
            container(
                text(format!(
                    "Showing top {max_display} of {total_visible} matches. Refine query to narrow results."
                ))
                .size(theme::fs(11.0))
                .style(theme::dim_text_style()),
            )
            .padding(12)
            .center_x(Length::Fill)
            .into(),
        );
    }

    let results = scrollable(column(result_elements))
        .id(get_results_scrollable_id())
        .height(Length::Fill)
        .on_scroll(|vp| Message::ResultsScrolled(vp.absolute_offset().y));

    let mut col = column![view_header, shadcn_iced::separator::separator()];
    if is_table {
        col = col
            .push(table_header_and_filters(app))
            .push(shadcn_iced::separator::separator());
    }
    if let Some(toolbar) = batch_toolbar {
        col = col.push(toolbar);
    }
    col = col.push(results);

    container(col)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn no_results_view(app: &App) -> Element<'_, Message> {
    let mut actions = row![].spacing(8).align_y(Alignment::Center);

    if app.has_active_filters() {
        actions = actions.push(
            button(text("Clear All Filters").size(theme::fs(12.0)))
                .on_press(Message::ClearFilters)
                .padding(Padding::from([6, 12]))
                .style(theme::primary_button()),
        );
    }

    let (mode_label, next_mode) = match app.search_mode {
        SearchMode::FullText => ("Switch to Filename Mode", SearchMode::Filename),
        SearchMode::Filename => ("Switch to Full Text", SearchMode::FullText),
    };
    actions = actions.push(
        button(text(mode_label).size(theme::fs(12.0)))
            .on_press(Message::SearchModeChanged(next_mode))
            .padding(Padding::from([6, 12]))
            .style(theme::secondary_button()),
    );

    actions = actions.push(
        button(text("Manage Folders").size(theme::fs(12.0)))
            .on_press(Message::TabChanged(Tab::Settings))
            .padding(Padding::from([6, 12]))
            .style(theme::ghost_button()),
    );

    container(
        column![
            load_icon_size("warning", 40.0),
            text("No matching results found")
                .size(theme::fs(17.0))
                .font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
            text("Try adjusting your query, switching modes, or clearing active filters")
                .size(theme::fs(13.0))
                .style(theme::dim_text_style()),
            Space::new().height(Length::Fixed(8.0)),
            actions,
            Space::new().height(Length::Fixed(12.0)),
            container(
                column![
                    text("Troubleshooting Suggestions:")
                        .size(theme::fs(12.0))
                        .font(Font {
                            weight: font::Weight::Bold,
                            ..Font::default()
                        }),
                    text("• Check spelling or try simpler keywords")
                        .size(theme::fs(12.0))
                        .style(theme::muted_text_style()),
                    text("• Switch between Full Text and Filename search modes")
                        .size(theme::fs(12.0))
                        .style(theme::muted_text_style()),
                    text("• Clear active file extension, size, or date filters")
                        .size(theme::fs(12.0))
                        .style(theme::muted_text_style()),
                ]
                .spacing(6)
            )
            .padding(16)
            .style(theme::padded_card_container)
            .max_width(500.0)
        ]
        .spacing(12)
        .align_x(Alignment::Center),
    )
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .width(Length::Fill)
    .into()
}

#[allow(clippy::too_many_lines)]
#[allow(clippy::elidable_lifetime_names)]
fn result_item_view<'a>(
    selected_index: Option<usize>,
    hovered_item_index: Option<usize>,
    selected_paths: &'a std::collections::HashSet<String>,
    i: usize,
    res: &'a FileItem,
) -> Element<'a, Message> {
    let is_selected = selected_index == Some(i);
    let is_hovered = hovered_item_index == Some(i);
    let is_batch_selected = selected_paths.contains(&res.path);

    let mut actions_row = row![].spacing(8).align_y(Alignment::Center);
    if is_hovered || is_selected {
        actions_row = actions_row.push(
            row![
                button(
                    row![
                        load_icon_size("external-link", 13.0),
                        text("Open").size(theme::fs(11.0))
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center)
                )
                .on_press(Message::OpenFile(res.path.clone()))
                .style(theme::ghost_button())
                .padding(Padding::from([3, 8])),
                button(
                    row![
                        load_icon_size("folder-open", 13.0),
                        text("Folder").size(theme::fs(11.0))
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center)
                )
                .on_press(Message::OpenFolder(res.path.clone()))
                .style(theme::ghost_button())
                .padding(Padding::from([3, 8])),
                button(load_icon_size("copy", 14.0))
                    .on_press(Message::CopyPath(res.path.clone()))
                    .style(theme::ghost_button())
                    .padding(Padding::new(4.0)),
            ]
            .spacing(4),
        );
    } else {
        actions_row = actions_row.push(Space::new().height(Length::Fixed(24.0)));
    }

    let file_icon_name = crate::iced_ui::icons::extension_icon(res.extension.as_deref());

    let path_for_toggle = res.path.clone();
    let card_content = column![
        row![
            button(load_icon_size(
                if is_batch_selected {
                    "check-square"
                } else {
                    "square"
                },
                16.0,
            ))
            .on_press(Message::ToggleResultSelection(path_for_toggle))
            .style(theme::ghost_button())
            .padding(Padding::new(2.0)),
            load_icon_size(file_icon_name, 18.0),
            text(&*res.title).size(theme::fs(14.0)).font(Font {
                weight: font::Weight::Bold,
                ..Font::default()
            }),
            Space::new().width(Length::Fill),
            actions_row,
        ]
        .spacing(10)
        .align_y(Alignment::Center),
        text(&res.path)
            .size(theme::fs(12.0))
            .style(theme::dim_text_style()),
        row![
            container(
                text(res.extension.as_deref().unwrap_or("FILE").to_uppercase())
                    .size(theme::fs(10.0))
                    .font(Font {
                        weight: font::Weight::Bold,
                        ..Font::default()
                    })
            )
            .padding(Padding::from([2, 6]))
            .style(|t| theme::file_badge_container(t, res.extension.as_deref())),
            text(format!(
                "{}  ·  {}",
                res.size
                    .map_or_else(|| "Unknown size".to_string(), crate::iced_ui::format_size),
                res.modified
                    .map_or_else(|| "Unknown date".to_string(), crate::iced_ui::format_date),
            ))
            .size(theme::fs(11.0))
            .style(theme::dim_text_style()),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
        if res.snippets.is_empty() {
            Element::from(Space::new().height(0))
        } else {
            let mut snippet_col = column![].spacing(6);
            for snippet in res.snippets.iter().take(3) {
                snippet_col = snippet_col.push(
                    container(parse_snippet(snippet))
                        .padding(Padding::new(8.0))
                        .width(Length::Fill)
                        .style(theme::hit_highlight_container),
                );
            }
            Element::from(snippet_col)
        }
    ]
    .spacing(6);

    let card_body = if is_selected {
        let accent_strip = container(Space::new().width(Length::Fixed(4.0)).height(Length::Fill))
            .style(|_t| container::Style {
                background: Some(iced::Background::Color(theme::ACCENT_BLUE)),
                border: iced::Border {
                    color: iced::Color::TRANSPARENT,
                    width: 0.0,
                    radius: iced::border::Radius::from(2.0),
                },
                ..Default::default()
            });

        row![
            accent_strip,
            container(card_content)
                .padding(Padding {
                    left: 10.0,
                    ..Padding::default()
                })
                .width(Length::Fill)
        ]
        .align_y(Alignment::Center)
        .width(Length::Fill)
    } else {
        row![container(card_content).width(Length::Fill)]
            .align_y(Alignment::Center)
            .width(Length::Fill)
    };

    let mut item_area = container(card_body)
        .padding(Padding::from([11, 14]))
        .style(if is_selected {
            theme::result_card_selected
        } else {
            theme::result_card_normal
        })
        .width(Length::Fill);

    if is_hovered && !is_selected {
        item_area = item_area.style(theme::result_card_hover);
    }

    let mouse_wrapper = mouse_area(item_area)
        .on_press(Message::ResultSelected(i))
        .on_right_press(Message::ShowContextMenu(i))
        .on_enter(Message::ItemHovered(Some(i)))
        .on_exit(Message::ItemHovered(None));

    container(mouse_wrapper)
        .padding(Padding {
            top: 3.0,
            bottom: 3.0,
            left: 10.0,
            right: 10.0,
        })
        .into()
}

fn sort_header_button(
    label: &str,
    col: Option<SortBy>,
    active: SortBy,
    descending: bool,
    width: Length,
) -> Element<'_, Message> {
    let arrow = if col == Some(active) {
        if descending { " ▼" } else { " ▲" }
    } else {
        ""
    };
    let content = text(format!("{label}{arrow}"))
        .size(theme::fs(11.5))
        .font(Font {
            weight: font::Weight::Bold,
            ..Font::default()
        });
    let btn = button(content)
        .style(theme::ghost_button())
        .padding(Padding::from([4, 6]))
        .width(width);
    match col {
        Some(sort_col) => btn.on_press(Message::SortColumnClicked(sort_col)).into(),
        None => btn.into(),
    }
}

fn column_resize_handle(col: usize, is_active: bool) -> Element<'static, Message> {
    let divider = container(
        container(
            Space::new()
                .width(Length::Fixed(1.0))
                .height(Length::Fixed(14.0)),
        )
        .style(move |t| container::Style {
            background: Some(iced::Background::Color(if is_active {
                theme::ACCENT_BLUE
            } else {
                shadcn_iced::tokens(t).palette.border
            })),
            ..Default::default()
        }),
    )
    .width(Length::Fixed(6.0))
    .height(Length::Fixed(22.0))
    .center_x(Length::Fixed(6.0))
    .center_y(Length::Fixed(22.0));

    mouse_area(divider)
        .on_press(Message::StartColumnResize(col))
        .interaction(iced::mouse::Interaction::ResizingHorizontally)
        .into()
}

fn table_header_and_filters(app: &App) -> Element<'_, Message> {
    let w = &app.table_col_widths;
    let active_col = app.resizing_column.map(|(c, _, _)| c);

    let headers = row![
        sort_header_button(
            "Name",
            Some(SortBy::Name),
            app.sort_by,
            app.sort_descending,
            Length::Fixed(w[0]),
        ),
        column_resize_handle(0, active_col == Some(0)),
        sort_header_button(
            "Modified",
            Some(SortBy::DateModified),
            app.sort_by,
            app.sort_descending,
            Length::Fixed(w[1]),
        ),
        column_resize_handle(1, active_col == Some(1)),
        sort_header_button("Path", None, app.sort_by, app.sort_descending, Length::Fill,),
        column_resize_handle(2, active_col == Some(2)),
        sort_header_button(
            "Type",
            None,
            app.sort_by,
            app.sort_descending,
            Length::Fixed(w[2]),
        ),
        column_resize_handle(3, active_col == Some(3)),
        sort_header_button(
            "Size",
            Some(SortBy::Size),
            app.sort_by,
            app.sort_descending,
            Length::Fixed(w[3]),
        ),
    ]
    .align_y(Alignment::Center);

    let filter_row = row![
        TextInput::new("eg: report", &app.column_filters.name)
            .on_input(|s| Message::ColumnFilterChanged(ColumnFilterField::Name, s))
            .size(theme::fs(11.0))
            .padding(Padding::from([5, 6]))
            .style(theme::bordered_input())
            .width(Length::Fixed(w[0])),
        Space::new().width(Length::Fixed(6.0)),
        TextInput::new("2024-01~2024-06", &app.column_filters.modified)
            .on_input(|s| Message::ColumnFilterChanged(ColumnFilterField::Modified, s))
            .size(theme::fs(11.0))
            .padding(Padding::from([5, 6]))
            .style(theme::bordered_input())
            .width(Length::Fixed(w[1])),
        Space::new().width(Length::Fixed(6.0)),
        TextInput::new("eg: work", &app.column_filters.path)
            .on_input(|s| Message::ColumnFilterChanged(ColumnFilterField::Path, s))
            .size(theme::fs(11.0))
            .padding(Padding::from([5, 6]))
            .style(theme::bordered_input())
            .width(Length::Fill),
        Space::new().width(Length::Fixed(6.0)),
        TextInput::new("pdf", &app.column_filters.ext)
            .on_input(|s| Message::ColumnFilterChanged(ColumnFilterField::Ext, s))
            .size(theme::fs(11.0))
            .padding(Padding::from([5, 6]))
            .style(theme::bordered_input())
            .width(Length::Fixed(w[2])),
        Space::new().width(Length::Fixed(6.0)),
        TextInput::new("1MB~10MB", &app.column_filters.size)
            .on_input(|s| Message::ColumnFilterChanged(ColumnFilterField::Size, s))
            .size(theme::fs(11.0))
            .padding(Padding::from([5, 6]))
            .style(theme::bordered_input())
            .width(Length::Fixed(w[3])),
    ]
    .align_y(Alignment::Center);

    container(column![headers, filter_row].spacing(4))
        .padding(Padding::from([4, 12]))
        .style(theme::header_container)
        .width(Length::Fill)
        .into()
}

fn table_row_view<'a>(
    selected_index: Option<usize>,
    hovered_item_index: Option<usize>,
    col_widths: &[f32; 4],
    i: usize,
    res: &'a FileItem,
) -> Element<'a, Message> {
    let is_selected = selected_index == Some(i);
    let is_hovered = hovered_item_index == Some(i);

    let file_name = std::path::Path::new(&res.path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(&res.title);
    let folder = std::path::Path::new(&res.path)
        .parent()
        .and_then(|p| p.to_str())
        .unwrap_or("");
    let modified = res
        .modified
        .map_or_else(|| "—".to_string(), crate::iced_ui::format_date);
    let ext = res
        .extension
        .as_deref()
        .unwrap_or("FILE")
        .to_ascii_uppercase();
    let size = res
        .size
        .map_or_else(|| "—".to_string(), crate::iced_ui::format_size);

    let row_content = row![
        container(
            text(file_name)
                .size(theme::fs(12.0))
                .wrapping(text::Wrapping::None)
        )
        .clip(true)
        .width(Length::Fixed(col_widths[0])),
        Space::new().width(Length::Fixed(6.0)),
        container(
            text(modified)
                .size(theme::fs(11.0))
                .wrapping(text::Wrapping::None)
                .style(theme::dim_text_style())
        )
        .clip(true)
        .width(Length::Fixed(col_widths[1])),
        Space::new().width(Length::Fixed(6.0)),
        container(
            text(folder)
                .size(theme::fs(11.0))
                .wrapping(text::Wrapping::None)
                .style(theme::dim_text_style())
        )
        .clip(true)
        .width(Length::Fill),
        Space::new().width(Length::Fixed(6.0)),
        container(
            text(ext)
                .size(theme::fs(10.5))
                .wrapping(text::Wrapping::None)
                .style(theme::muted_text_style())
        )
        .clip(true)
        .width(Length::Fixed(col_widths[2])),
        Space::new().width(Length::Fixed(6.0)),
        container(
            text(size)
                .size(theme::fs(11.0))
                .wrapping(text::Wrapping::None)
                .style(theme::dim_text_style())
        )
        .clip(true)
        .width(Length::Fixed(col_widths[3])),
    ]
    .align_y(Alignment::Center);

    let mut row_box = container(row_content)
        .padding(Padding::from([6, 12]))
        .height(Length::Fixed(32.0))
        .width(Length::Fill)
        .style(if is_selected {
            theme::result_card_selected
        } else {
            theme::result_card_normal
        });

    if is_hovered && !is_selected {
        row_box = row_box.style(theme::result_card_hover);
    }

    mouse_area(row_box)
        .on_press(Message::ResultSelected(i))
        .on_right_press(Message::ShowContextMenu(i))
        .on_enter(Message::ItemHovered(Some(i)))
        .on_exit(Message::ItemHovered(None))
        .into()
}
