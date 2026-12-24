use egui::{Context, Ui};
use std::time::{Duration, Instant};

/// Focus timer state and user interface.
pub struct TempoWorkspace {
    duration: Duration,
    remaining: Duration,
    running_since: Option<Instant>,
    completed_sessions: u32,
}

impl Default for TempoWorkspace {
    fn default() -> Self {
        let duration = Duration::from_secs(25 * 60);
        Self {
            duration,
            remaining: duration,
            running_since: None,
            completed_sessions: 0,
        }
    }
}

impl TempoWorkspace {
    /// Draws a configurable focus timer with start, pause, and reset controls.
    pub fn ui(&mut self, context: &Context, ui: &mut Ui) {
        self.tick();
        ui.add_space(24.0);
        ui.vertical_centered(|ui| {
            ui.heading("Tempo");
            ui.label(egui::RichText::new("Make room for focused work").weak());
            ui.add_space(30.0);
            ui.heading(
                egui::RichText::new(format_duration(self.remaining))
                    .size(72.0)
                    .monospace(),
            );
            ui.label(format!(
                "{} focus sessions completed",
                self.completed_sessions
            ));
            ui.add_space(18.0);
            ui.horizontal(|ui| {
                if self.running_since.is_some() {
                    if ui.button("Pause").clicked() {
                        self.pause();
                    }
                } else if ui.button("Start focus").clicked() {
                    self.running_since = Some(Instant::now());
                }
                if ui.button("Reset").clicked() {
                    self.running_since = None;
                    self.remaining = self.duration;
                }
            });
            ui.add_space(12.0);
            ui.label("Session length");
            ui.horizontal(|ui| {
                for minutes in [15_u64, 25, 45, 60] {
                    if ui
                        .selectable_label(
                            self.duration.as_secs() == minutes * 60,
                            format!("{minutes} min"),
                        )
                        .clicked()
                    {
                        self.duration = Duration::from_secs(minutes * 60);
                        self.remaining = self.duration;
                        self.running_since = None;
                    }
                }
            });
        });
        if self.running_since.is_some() {
            context.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn tick(&mut self) {
        let Some(started) = self.running_since else {
            return;
        };
        let elapsed = started.elapsed();
        if elapsed >= self.remaining {
            self.remaining = Duration::ZERO;
            self.running_since = None;
            self.completed_sessions += 1;
        } else {
            self.remaining -= elapsed;
            self.running_since = Some(Instant::now());
        }
    }

    fn pause(&mut self) {
        self.tick();
        self.running_since = None;
    }
}

fn format_duration(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_timer_starts_at_twenty_five_minutes() {
        let timer = TempoWorkspace::default();
        assert_eq!(timer.remaining, Duration::from_secs(25 * 60));
        assert_eq!(format_duration(timer.remaining), "25:00");
    }

    #[test]
    fn duration_displays_seconds_after_minutes() {
        assert_eq!(format_duration(Duration::from_secs(61)), "01:01");
    }
}
