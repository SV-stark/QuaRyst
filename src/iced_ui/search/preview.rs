//! The right-hand preview pane: highlighted document rendering.
//!
//! `render_element` maps a parsed document element to a styled widget. It is
//! preview-specific presentation rather than result presentation, so it lives
//! here rather than in `results`.

use super::super::model::PreviewMode;
use super::super::{App, Message, theme};
use super::snippet::parse_snippet;
use crate::iced_ui::icons::{load_icon, load_icon_size};
use crate::models::{DocumentElementHighlight, ElementType};
use iced::widget::{
    Space, button, column, container, image, rich_text, row, scrollable, span, text,
};
use iced::{Alignment, ContentFit, Element, Font, Length, Padding, font};

fn is_image_ext(ext: &str) -> bool {
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "ico"
    )
}

fn preview_header<'a>(
    res: Option<&'a crate::iced_ui::FileItem>,
    title: &'a str,
    file_icon: &'a str,
) -> Element<'a, Message> {
    let quick_actions: Element<'_, Message> = res.map_or_else(
        || row![].into(),
        |r| {
            row![
                button(
                    row![
                        load_icon_size("external-link", 13.0),
                        text("Open").size(theme::fs(11.0))
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center)
                )
                .on_press(Message::OpenFile(r.path.clone()))
                .style(theme::ghost_button())
                .padding(Padding::from([4, 8])),
                button(
                    row![
                        load_icon_size("folder-open", 13.0),
                        text("Folder").size(theme::fs(11.0))
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center)
                )
                .on_press(Message::OpenFolder(r.path.clone()))
                .style(theme::ghost_button())
                .padding(Padding::from([4, 8])),
                button(load_icon_size("copy", 14.0))
                    .on_press(Message::CopyPath(r.path.clone()))
                    .style(theme::ghost_button())
                    .padding(Padding::new(5.0)),
            ]
            .spacing(4)
            .into()
        },
    );

    container(
        row![
            load_icon_size(file_icon, 20.0),
            column![
                text(title).size(theme::fs(14.0)).font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                }),
                text(res.map_or("", |r| &*r.path))
                    .size(theme::fs(11.0))
                    .style(theme::dim_text_style()),
            ]
            .spacing(2)
            .width(Length::Fill),
            quick_actions,
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .padding(Padding {
        top: 12.0,
        bottom: 12.0,
        left: 18.0,
        right: 18.0,
    })
    .style(theme::header_container)
    .width(Length::Fill)
    .into()
}

fn render_element(element: &DocumentElementHighlight) -> Element<'_, Message> {
    let spans = element
        .spans
        .iter()
        .map(|(text_part, color_opt)| {
            let mut s: iced::widget::text::Span<'_, Message> =
                span(text_part).size(theme::fs(13.0));
            if element.element_type == ElementType::CodeBlock {
                s = s.font(Font::MONOSPACE);
            }
            if let Some([r, g, b, a]) = color_opt {
                s = s.color(iced::Color::from_rgba(*r, *g, *b, *a));
            }
            s
        })
        .collect::<Vec<iced::widget::text::Span<'_, Message>>>();

    let content = rich_text(spans);

    match element.element_type {
        ElementType::Title => container(content.size(theme::fs(22.0)).font(Font {
            weight: font::Weight::Bold,
            ..Font::default()
        }))
        .padding(Padding {
            bottom: 14.0,
            ..Padding::default()
        })
        .into(),
        ElementType::Heading => container(content.size(theme::fs(16.0)).font(Font {
            weight: font::Weight::Bold,
            ..Font::default()
        }))
        .padding(Padding {
            top: 10.0,
            bottom: 6.0,
            ..Padding::default()
        })
        .into(),
        ElementType::ListItem => row![text(" • ").size(theme::fs(13.0)), content]
            .spacing(8)
            .into(),
        ElementType::CodeBlock => container(content)
            .padding(12)
            .style(theme::code_block_container)
            .width(Length::Fill)
            .into(),
        ElementType::Table => container(content)
            .padding(10)
            .style(theme::badge_container)
            .width(Length::Fill)
            .into(),
        _ => content.into(),
    }
}

#[allow(clippy::too_many_lines)]
pub(super) fn right_panel(app: &App) -> Element<'_, Message> {
    let selected_res = app.selected_index.and_then(|i| app.results.get(i));
    if let Some(r) = selected_res
        && r.extension.as_deref().is_some_and(is_image_ext)
    {
        let header = preview_header(Some(r), &r.title, "file-image");
        let img = image(image::Handle::from_path(&r.path))
            .width(Length::Fill)
            .height(Length::Fill)
            .content_fit(ContentFit::ScaleDown);

        return column![
            header,
            shadcn_iced::separator::separator(),
            container(img)
                .padding(Padding::new(18.0))
                .center_x(Length::Fill)
                .center_y(Length::Fill)
                .width(Length::Fill)
                .height(Length::Fill),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .into();
    }

    app.preview_result.as_ref().map_or_else(
        || {
            container(
                column![
                    load_icon_size("file-text", 44.0),
                    text(if app.is_loading_preview {
                        "Loading document contents..."
                    } else {
                        "Select a search result to preview"
                    })
                    .size(theme::fs(16.0))
                    .font(Font {
                        weight: font::Weight::Bold,
                        ..Font::default()
                    }),
                    text("Snippets and document preview will appear here")
                        .size(theme::fs(12.0))
                        .style(theme::dim_text_style()),
                ]
                .spacing(12)
                .align_x(Alignment::Center),
            )
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
        },
        |preview_result| {
            let res = app.selected_index.and_then(|i| app.results.get(i));

            let ext = res.and_then(|r| r.extension.as_deref()).unwrap_or("txt");
            let title = res.map_or("Document Preview", |r| &*r.title);

            let file_icon = match ext.to_lowercase().as_str() {
                "pdf" | "txt" | "md" | "doc" => "file-text",
                "rs" | "py" | "js" | "ts" | "cpp" | "c" | "json" => "file-code",
                "png" | "jpg" | "jpeg" | "svg" => "file-image",
                _ => "file",
            };

            let header = preview_header(res, title, file_icon);

            let matching_elements: Vec<(usize, &DocumentElementHighlight)> = preview_result
                .elements
                .iter()
                .enumerate()
                .filter(|(_, el)| el.spans.iter().any(|(_, color)| color.is_some()))
                .map(|(idx, el)| (idx + 1, el))
                .collect();

            let is_full = app.preview_mode == PreviewMode::Full;
            let total_matches = matching_elements.len();
            let current_match = if total_matches == 0 {
                0
            } else {
                app.preview_match_index.min(total_matches - 1) + 1
            };

            let mut mode_toggle = row![
                button(text("Full Text").size(theme::fs(11.0)))
                    .on_press(Message::PreviewModeChanged(PreviewMode::Full))
                    .style(move |t, s| {
                        if is_full {
                            theme::primary_button()(t, s)
                        } else {
                            theme::ghost_button()(t, s)
                        }
                    })
                    .padding(Padding::from([4, 10])),
                button(text(format!("Matches ({total_matches})")).size(theme::fs(11.0)))
                    .on_press(Message::PreviewModeChanged(PreviewMode::Matches))
                    .style(move |t, s| {
                        if is_full {
                            theme::ghost_button()(t, s)
                        } else {
                            theme::primary_button()(t, s)
                        }
                    })
                    .padding(Padding::from([4, 10])),
            ]
            .spacing(6)
            .align_y(Alignment::Center);

            if total_matches > 0 {
                mode_toggle = mode_toggle.push(
                    container(
                        row![
                            button(text("▲").size(theme::fs(10.0)))
                                .on_press(Message::PrevPreviewMatch)
                                .style(theme::ghost_button())
                                .padding(Padding::from([3, 6])),
                            text(format!("{current_match}/{total_matches}"))
                                .size(theme::fs(11.0))
                                .style(theme::dim_text_style()),
                            button(text("▼").size(theme::fs(10.0)))
                                .on_press(Message::NextPreviewMatch)
                                .style(theme::ghost_button())
                                .padding(Padding::from([3, 6])),
                        ]
                        .spacing(4)
                        .align_y(Alignment::Center),
                    )
                    .padding(Padding::from([1, 4]))
                    .style(theme::badge_container),
                );
            }

            let active_match_idx = if total_matches == 0 {
                None
            } else {
                Some(app.preview_match_index.min(total_matches - 1))
            };
            let active_elem_idx = active_match_idx
                .and_then(|m_idx| matching_elements.get(m_idx))
                .map(|(line_no, _)| line_no - 1);

            let content: Element<'_, Message> = match app.preview_mode {
                PreviewMode::Full => column(preview_result.elements.iter().enumerate().map(|(idx, el)| {
                    if active_elem_idx == Some(idx) {
                        container(render_element(el))
                            .padding(Padding::from([4, 8]))
                            .style(theme::active_match_container)
                            .width(Length::Fill)
                            .into()
                    } else {
                        render_element(el)
                    }
                }))
                .spacing(10)
                .into(),
                PreviewMode::Matches => {
                    if matching_elements.is_empty() {
                        text("No inline highlights in the previewed excerpt. Switch to Full Text to read the document.")
                            .size(theme::fs(12.0))
                            .style(theme::dim_text_style())
                            .into()
                    } else {
                        column(
                            matching_elements
                                .into_iter()
                                .take(400)
                                .enumerate()
                                .map(|(m_idx, (line_no, el))| {
                                    let is_active = active_match_idx == Some(m_idx);
                                    container(
                                        row![
                                            text(format!("{line_no}"))
                                                .font(Font::MONOSPACE)
                                                .size(theme::fs(11.0))
                                                .style(theme::dim_text_style())
                                                .width(Length::Fixed(34.0)),
                                            container(render_element(el)).width(Length::Fill),
                                        ]
                                        .spacing(8)
                                        .align_y(Alignment::Start),
                                    )
                                    .padding(Padding::from([6, 10]))
                                    .style(if is_active {
                                        theme::active_match_container
                                    } else {
                                        theme::hit_highlight_container
                                    })
                                    .width(Length::Fill)
                                    .into()
                                }),
                        )
                        .spacing(6)
                        .into()
                    }
                }
            };

            let snippets: Element<'_, Message> = res.map_or_else(
                || column![].into(),
                |r| {
                    if r.snippets.is_empty() {
                        column![].into()
                    } else {
                        column![
                            row![
                                load_icon_size("sparkles", 14.0),
                                text("Matching Snippets")
                                    .size(theme::fs(13.0))
                                    .font(Font {
                                        weight: font::Weight::Bold,
                                        ..Font::default()
                                    })
                                    .style(theme::muted_text_style()),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                            column(
                                r.snippets
                                    .iter()
                                    .enumerate()
                                    .map(|(i, s)| hit_row(i + 1, s))
                            )
                            .spacing(8)
                        ]
                        .spacing(10)
                        .into()
                    }
                },
            );

            let body = scrollable(
                column![
                    row![
                        container(
                            row![
                                load_icon("file-text"),
                                text(format!(
                                    "{} structural elements parsed",
                                    preview_result.elements.len()
                                ))
                                .size(theme::fs(11.0))
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center)
                        )
                        .style(theme::badge_container)
                        .padding(Padding {
                            top: 5.0,
                            bottom: 5.0,
                            left: 10.0,
                            right: 10.0,
                        }),
                        Space::new().width(Length::Fill),
                        mode_toggle,
                    ]
                    .align_y(Alignment::Center),
                    snippets,
                    Space::new().height(6.0),
                    text("Document Content")
                        .size(theme::fs(13.0))
                        .font(Font {
                            weight: font::Weight::Bold,
                            ..Font::default()
                        })
                        .style(theme::muted_text_style()),
                    container(content)
                        .padding(Padding::new(18.0))
                        .style(theme::main_content_container),
                ]
                .spacing(18)
                .padding(Padding::new(18.0)),
            )
            .id(crate::iced_ui::model::get_preview_scrollable_id())
            .height(Length::Fill);

            column![header, shadcn_iced::separator::separator(), body]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        },
    )
}

fn hit_row(idx: usize, content: &str) -> Element<'_, Message> {
    container(
        row![
            text(format!("{idx}."))
                .size(theme::fs(12.0))
                .font(Font {
                    weight: font::Weight::Bold,
                    ..Font::default()
                })
                .style(theme::dim_text_style()),
            container(parse_snippet(content)).width(Length::Fill),
            button(load_icon_size("copy", 13.0))
                .on_press(Message::CopySnippet(content.to_string()))
                .style(theme::ghost_button())
                .padding(Padding::new(4.0)),
        ]
        .spacing(10)
        .align_y(Alignment::Start),
    )
    .padding(Padding::new(10.0))
    .style(theme::hit_highlight_container)
    .width(Length::Fill)
    .into()
}
