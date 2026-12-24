use crate::{Task, TaskList, TaskStore};
use egui::{Context, Ui};
use std::path::PathBuf;
use uuid::Uuid;

/// Stateful Taskora task-list workspace.
pub struct TaskoraWorkspace {
    store: TaskStore,
    draft_title: String,
    draft_details: String,
    selected: Option<Uuid>,
    error: Option<String>,
}

impl TaskoraWorkspace {
    /// Opens Taskora's local task file.
    pub fn open(path: impl Into<PathBuf>) -> Result<Self, std::io::Error> {
        Ok(Self {
            store: TaskStore::open(path)?,
            draft_title: String::new(),
            draft_details: String::new(),
            selected: None,
            error: None,
        })
    }

    /// Draws the task list, editor, completion controls, and create action.
    pub fn ui(&mut self, context: &Context, ui: &mut Ui) {
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            ui.heading("Taskora");
            ui.label(egui::RichText::new("Tasks that move with you").weak());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("＋ Add task").clicked() {
                    self.add_task();
                }
            });
        });
        ui.separator();
        if let Some(error) = &self.error {
            ui.colored_label(egui::Color32::DARK_RED, error);
        }

        let tasks = self.store.list().tasks.clone();
        ui.columns(2, |columns| {
            columns[0].heading(format!("Tasks ({})", tasks.len()));
            for task in &tasks {
                let mut completed = task.completed;
                let response = columns[0].checkbox(&mut completed, &task.title);
                if response.changed() {
                    let mut list = self.store.list().clone();
                    if let Some(stored) = list.tasks.iter_mut().find(|item| item.id == task.id) {
                        stored.completed = completed;
                    }
                    self.save(list);
                }
                if response.clicked() {
                    self.selected = Some(task.id);
                    self.draft_title = task.title.clone();
                    self.draft_details = task.details.clone();
                }
            }

            columns[1].heading("Task details");
            if let Some(id) = self.selected {
                columns[1]
                    .add(egui::TextEdit::singleline(&mut self.draft_title).hint_text("Task title"));
                columns[1].add(
                    egui::TextEdit::multiline(&mut self.draft_details)
                        .desired_rows(6)
                        .hint_text("Details"),
                );
                columns[1].horizontal(|ui| {
                    if ui.button("Save").clicked() {
                        let mut list = self.store.list().clone();
                        if let Some(task) = list.tasks.iter_mut().find(|task| task.id == id) {
                            task.title = self.draft_title.trim().to_owned();
                            task.details.clone_from(&self.draft_details);
                            self.save(list);
                        } else {
                            self.error = Some("This task no longer exists.".to_owned());
                        }
                    }
                    if ui.button("Delete").clicked() {
                        let mut list = self.store.list().clone();
                        list.tasks.retain(|task| task.id != id);
                        if self.save(list) {
                            self.selected = None;
                        }
                    }
                });
            } else {
                columns[1].label("Choose a task to edit or add a new one.");
            }
        });
        context.request_repaint_after(std::time::Duration::from_secs(1));
    }

    fn add_task(&mut self) {
        let mut list = self.store.list().clone();
        let task = Task::new("New task");
        let task_id = task.id;
        list.tasks.push(task);
        if self.save(list) {
            self.selected = Some(task_id);
            self.draft_title = "New task".to_owned();
            self.draft_details.clear();
        }
    }

    fn save(&mut self, list: TaskList) -> bool {
        match self.store.save(list) {
            Ok(()) => {
                self.error = None;
                true
            }
            Err(error) => {
                self.error = Some(format!("Could not save tasks: {error}"));
                false
            }
        }
    }
}
