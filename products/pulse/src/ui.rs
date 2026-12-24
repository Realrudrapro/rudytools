use egui::{Context, Ui};
use std::time::Duration;
use sysinfo::System;

/// Read-only local CPU and memory monitor.
pub struct PulseWorkspace {
    system: System,
}

impl Default for PulseWorkspace {
    fn default() -> Self {
        Self {
            system: System::new_all(),
        }
    }
}

impl PulseWorkspace {
    /// Refreshes and renders local system usage.
    pub fn ui(&mut self, context: &Context, ui: &mut Ui) {
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        ui.add_space(12.0);
        ui.heading("Pulse");
        ui.label("Read-only system activity from this device.");
        ui.separator();
        let cpu = self.system.global_cpu_usage();
        let memory_used = self.system.used_memory();
        let memory_total = self.system.total_memory();
        ui.label(format!("CPU usage: {cpu:.1}%"));
        ui.add(egui::ProgressBar::new((cpu / 100.0).clamp(0.0, 1.0)));
        ui.label(format!(
            "Memory: {:.2} / {:.2} GiB",
            memory_used as f64 / 1_073_741_824.0,
            memory_total as f64 / 1_073_741_824.0
        ));
        ui.add(egui::ProgressBar::new(memory_ratio(
            memory_used,
            memory_total,
        )));
        context.request_repaint_after(Duration::from_secs(2));
    }
}

/// Returns a safe 0-1 memory fraction, including when a platform reports no total memory.
pub fn memory_ratio(used: u64, total: u64) -> f32 {
    if total == 0 {
        0.0
    } else {
        (used as f64 / total as f64).clamp(0.0, 1.0) as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_fraction_handles_zero_and_overreported_values() {
        assert_eq!(memory_ratio(1, 0), 0.0);
        assert_eq!(memory_ratio(25, 100), 0.25);
        assert_eq!(memory_ratio(120, 100), 1.0);
    }
}
