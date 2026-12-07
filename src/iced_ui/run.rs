//! Window construction and the Iced application entry point.
//!
//! Separate from dispatch so the module tree reflects the Elm architecture's
//! three phases: `model` (state), `update` (commands), `view` (rendering), with
//! wiring here rather than mixed into the state module.

use super::icons;
use super::state::{App, app_theme};
use super::{Message, subscription, update};
use crate::commands::AppState;
use crate::scanner::ProgressEvent;
use iced::Task;
use parking_lot::Mutex;
use shadcn_iced::prelude::ApplicationExt;
use std::sync::Arc;

/// Renders the active screen.
#[must_use]
pub fn view(app: &App) -> iced::Element<'_, Message> {
    match app.active_tab {
        super::model::Tab::Search => super::search::search_view(app),
        super::model::Tab::Settings => super::settings::settings_view(app),
    }
}

/// Window title, reflecting indexing progress so the task is visible when the
/// window is not focused.
#[must_use]
pub fn app_title(app: &App) -> String {
    app.rebuild_status.as_ref().map_or_else(
        || "QuaRyst".to_string(),
        |status| format!("QuaRyst - {status}"),
    )
}

/// Runs the application to completion.
///
/// Returns a `FlashError` rather than panicking: under the release profile's
/// `panic = "abort"` a panic would terminate the process with no unwinding and
/// no chance to persist the index or write a crash note.
pub fn run_ui(
    state: &Result<Arc<AppState>, String>,
    progress_rx: flume::Receiver<ProgressEvent>,
    activation_rx: Option<flume::Receiver<Option<String>>>,
    initial_dir: Option<String>,
) -> crate::error::Result<()> {
    let state_clone = state.clone();
    let progress_rx = Arc::new(Mutex::new(Some(progress_rx)));
    let activation_rx = Arc::new(Mutex::new(activation_rx));
    let initial_dir_clone = initial_dir;
    iced::application(
        move || {
            let rx = progress_rx.lock().take();
            let act_rx = activation_rx.lock().take();
            let app = App::new(state_clone.clone(), rx, act_rx, initial_dir_clone.clone());

            let mut tasks = vec![iced::widget::operation::focus(
                super::model::get_search_input_id(),
            )];

            if app.settings.auto_index_on_startup && !app.settings.index_dirs.is_empty() {
                tasks.push(Task::done(Message::SyncIndex));
            }

            if !app.search_query.is_empty() {
                tasks.push(Task::done(Message::SearchSubmitted));
            }

            // Only reached when the user opted in; the app otherwise makes no
            // network requests at all.
            if app.settings.check_updates_on_startup {
                tasks.push(Task::future(async {
                    let res =
                        tokio::task::spawn_blocking(crate::system::updater::check_for_updates)
                            .await;
                    match res {
                        Ok(Ok(check)) if check.update_available => {
                            tracing::info!(
                                "Update available: current={}, latest={}",
                                check.current_version,
                                check.latest_version
                            );
                            Message::UpdateAvailable(check.latest_version)
                        }
                        Ok(Ok(check)) => {
                            tracing::info!("Running latest version ({})", check.current_version);
                            Message::NoOp
                        }
                        Ok(Err(e)) => {
                            tracing::warn!("Update check failed: {e}");
                            Message::NoOp
                        }
                        Err(e) => {
                            tracing::warn!("Update check task failed: {e}");
                            Message::NoOp
                        }
                    }
                }));
            }

            (app, Task::batch(tasks))
        },
        update,
        view,
    )
    .title(app_title)
    .theme(app_theme)
    .subscription(subscription)
    .shadcn_iced()
    .font(icons::FONT_BYTES)
    .font(icons::INTER_FONT_BYTES)
    .default_font(icons::INTER_FONT)
    .run()
    .map_err(|e| crate::error::FlashError::config("run_ui", format!("Iced failed to run: {e}")))
}
