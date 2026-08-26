use super::*;

impl App {
    pub(super) fn refresh_terminal_palette(&mut self, tui: &mut tui::Tui) {
        match tui.refresh_terminal_palette() {
            Ok(Some(_)) => {
                self.restore_runtime_theme_from_config();
                self.refresh_status_line();
            }
            Ok(None) => {
                tracing::debug!("terminal did not report colors after scheme change");
            }
            Err(err) => {
                tracing::warn!(error = %err, "failed to refresh terminal colors");
            }
        }
    }
}
