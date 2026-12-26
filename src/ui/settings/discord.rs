//! Settings → Discord: what the Discord profile shows.

use super::rows::Rows;
use super::{section, status_line, SettingsAction, SettingsView};
use crate::config::Config;
use crate::integrations::discord_rpc::ConnectionState;
use crate::theme;

/// The state of the connection, with its buttons.
pub fn show(
    ui: &mut egui::Ui,
    enabled: bool,
    view: &SettingsView,
    actions: &mut Vec<SettingsAction>,
) {
    section(ui, "Connection");
    // The connection runs in the background: keep its status fresh while visible.
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(500));
    if !view.discord_configured {
        status_line(ui, theme::text_secondary(), "Not configured in this build");
    } else {
        match &view.discord_state {
            ConnectionState::NotConfigured => {
                status_line(ui, theme::text_secondary(), "Not configured in this build")
            }
            ConnectionState::Disabled => status_line(ui, theme::text_secondary(), "Off"),
            ConnectionState::Connecting => status_line(ui, theme::accent(), "Connecting…"),
            ConnectionState::Connected => status_line(ui, theme::success(), "Connected to Discord"),
            ConnectionState::NotConnected { reason, retry_in } => {
                let text = match retry_in {
                    Some(d) => format!("Not connected — {reason} (retrying in {}s)", d.as_secs()),
                    None => format!("Not connected — {reason}"),
                };
                status_line(ui, theme::text_secondary(), &text);
            }
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(enabled, egui::Button::new("Connect / Retry"))
                .clicked()
            {
                actions.push(SettingsAction::DiscordRetry);
            }
            if ui
                .add_enabled(
                    matches!(view.discord_state, ConnectionState::Connected),
                    egui::Button::new("Disconnect"),
                )
                .clicked()
            {
                actions.push(SettingsAction::DiscordDisconnect);
            }
        });
    }
}

pub fn options(rows: &mut Rows<'_>, config: &mut Config) {
    let d = &mut config.discord;
    rows.section("Discord");
    rows.toggle(
        &mut d.enabled,
        "Show Kagero in my Discord profile",
        "Uses the Discord app on this computer; no account details are needed.",
    );
    rows.section("What to share");
    rows.toggle(
        &mut d.show_mode,
        "What I'm doing",
        "Drawing, animating, exporting…",
    );
    rows.toggle(
        &mut d.show_project_name,
        "The project name",
        "Only the file name, never the folder, your user name or anything from the image.",
    );
    rows.toggle(&mut d.show_timer, "Elapsed time", "");
    rows.toggle(&mut d.show_button, "A “Get Kagero” button", "");
    rows.section("Behavior");
    rows.toggle(
        &mut d.auto_reconnect,
        "Reconnect automatically",
        "When Discord starts after Kagero.",
    );
    rows.toggle(
        &mut d.clear_on_disable,
        "Clear my status when turned off",
        "",
    );
}
