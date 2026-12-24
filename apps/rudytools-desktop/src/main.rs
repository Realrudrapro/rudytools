//! Native RudyTools desktop shell and global navigation.

use clipnest::ClipnestWorkspace;
use convertly::ConvertlyWorkspace;
use daybook::DaybookWorkspace;
use diskwise::DiskwiseWorkspace;
use eframe::egui;
use ledger::LedgerWorkspace;
use numeris::NumerisWorkspace;
use pulse::PulseWorkspace;
use qraft::QraftWorkspace;
use rudy_config::{ConfigError, FontPreference, ThemePreference, UiDensity, UserPreferences};
use rudy_core::{product_catalog, ProductAvailability, ProductCategory, ProductDescriptor};
use rudy_ui::{apply_typography, set_theme_preference};
use rutex::RutexWorkspace;
use seekr::SeekrWorkspace;
use sortify::SortifyWorkspace;
use std::path::PathBuf;
use taskora::TaskoraWorkspace;
use tempo::TempoWorkspace;

fn main() -> eframe::Result<()> {
    if let Err(error) = rudy_logging::init() {
        eprintln!("Could not initialize application logging: {error}");
    }

    let icon_image = image::load_from_memory(include_bytes!("../assets/favicon.ico"))
        .map_err(|error| eframe::Error::AppCreation(Box::new(error)))?;
    let icon = egui::IconData {
        rgba: icon_image.to_rgba8().into_raw(),
        width: icon_image.width(),
        height: icon_image.height(),
    };

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RudyTools Desktop")
            .with_icon(icon)
            .with_inner_size([1120.0, 760.0])
            .with_min_inner_size([760.0, 520.0]),
        ..Default::default()
    };

    eframe::run_native(
        "RudyTools Desktop",
        options,
        Box::new(|creation_context| {
            let app = RudyToolsApp::default();
            app.apply_theme(&creation_context.egui_ctx);
            Ok(Box::new(app))
        }),
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Page {
    #[default]
    Dashboard,
    Rutex,
    Taskora,
    Tempo,
    Daybook,
    Ledger,
    Convertly,
    Numeris,
    Pulse,
    Diskwise,
    Clipnest,
    Sortify,
    Seekr,
    Qraft,
    Products,
    Favorites,
    Settings,
}

enum CatalogAction {
    Open(String),
    ToggleFavorite(String),
}

struct RudyToolsApp {
    page: Page,
    preferences: UserPreferences,
    preferences_path: Option<PathBuf>,
    accent_input: String,
    preferences_error: Option<String>,
    search: String,
    catalog_category: Option<ProductCategory>,
    rutex: Result<RutexWorkspace, String>,
    taskora: Result<TaskoraWorkspace, String>,
    tempo: TempoWorkspace,
    daybook: Result<DaybookWorkspace, String>,
    ledger: Result<LedgerWorkspace, String>,
    convertly: ConvertlyWorkspace,
    numeris: NumerisWorkspace,
    pulse: PulseWorkspace,
    diskwise: DiskwiseWorkspace,
    clipnest: ClipnestWorkspace,
    sortify: SortifyWorkspace,
    seekr: SeekrWorkspace,
    qraft: QraftWorkspace,
}

impl Default for RudyToolsApp {
    fn default() -> Self {
        let preferences_path =
            rudy_platform::user_config_dir().map(|directory| directory.join("preferences.toml"));
        let (preferences, preferences_error) = match preferences_path.as_deref() {
            Some(path) => match UserPreferences::load(path) {
                Ok(preferences) => (preferences, None),
                Err(ConfigError::Io(error)) if error.kind() == std::io::ErrorKind::NotFound => {
                    (UserPreferences::default(), None)
                }
                Err(error) => (UserPreferences::default(), Some(error.to_string())),
            },
            None => (
                UserPreferences::default(),
                Some("No user configuration directory is available.".to_owned()),
            ),
        };
        let rutex = rutex_data_path()
            .ok_or_else(|| {
                "The operating system did not provide a RudyTools data directory.".to_owned()
            })
            .and_then(|path| RutexWorkspace::open(path).map_err(|error| error.to_string()));
        let taskora = taskora_data_path()
            .ok_or_else(|| {
                "The operating system did not provide a RudyTools data directory.".to_owned()
            })
            .and_then(|path| TaskoraWorkspace::open(path).map_err(|error| error.to_string()));
        let daybook = product_data_path("daybook", "events.json")
            .ok_or_else(|| {
                "The operating system did not provide a RudyTools data directory.".to_owned()
            })
            .and_then(|path| DaybookWorkspace::open(path).map_err(|error| error.to_string()));
        let ledger = product_data_path("ledger", "expenses.json")
            .ok_or_else(|| {
                "The operating system did not provide a RudyTools data directory.".to_owned()
            })
            .and_then(|path| LedgerWorkspace::open(path).map_err(|error| error.to_string()));
        Self {
            page: Page::Dashboard,
            accent_input: preferences
                .accent_color
                .clone()
                .unwrap_or_else(|| "#9C703E".to_owned()),
            preferences,
            preferences_path,
            preferences_error,
            search: String::new(),
            catalog_category: None,
            rutex,
            taskora,
            tempo: TempoWorkspace::default(),
            daybook,
            ledger,
            convertly: ConvertlyWorkspace::default(),
            numeris: NumerisWorkspace::default(),
            pulse: PulseWorkspace::default(),
            diskwise: DiskwiseWorkspace::default(),
            clipnest: ClipnestWorkspace::default(),
            sortify: SortifyWorkspace::default(),
            seekr: SeekrWorkspace::default(),
            qraft: QraftWorkspace::default(),
        }
    }
}

impl RudyToolsApp {
    fn apply_theme(&self, context: &egui::Context) {
        let preference = match self.preferences.theme {
            ThemePreference::System => egui::ThemePreference::System,
            ThemePreference::Light => egui::ThemePreference::Light,
            ThemePreference::Dark => egui::ThemePreference::Dark,
        };
        let accent = parse_accent(&self.accent_input)
            .unwrap_or_else(|| egui::Color32::from_rgb(156, 112, 62));
        set_theme_preference(context, preference, accent);
        let family = match self.preferences.font {
            FontPreference::Proportional => egui::FontFamily::Proportional,
            FontPreference::Monospace => egui::FontFamily::Monospace,
        };
        apply_typography(
            context,
            family,
            self.preferences.font_size,
            self.preferences.density == UiDensity::Compact,
        );
    }

    fn persist_preferences(&mut self) {
        let Some(path) = self.preferences_path.as_deref() else {
            self.preferences_error = Some("No user configuration directory is available.".into());
            return;
        };
        match self.preferences.save(path) {
            Ok(()) => self.preferences_error = None,
            Err(error) => self.preferences_error = Some(error.to_string()),
        }
    }

    fn navigate_to(&mut self, page: Page) {
        self.page = page;
        let Some(product_id) = page.product_id() else {
            return;
        };
        self.preferences
            .recently_used
            .retain(|recent| recent != product_id);
        self.preferences
            .recently_used
            .insert(0, product_id.to_owned());
        self.preferences.recently_used.truncate(10);
        self.persist_preferences();
    }

    fn toggle_favorite(&mut self, product_id: &str) {
        if self
            .preferences
            .favorites
            .iter()
            .any(|favorite| favorite == product_id)
        {
            self.preferences
                .favorites
                .retain(|favorite| favorite != product_id);
        } else {
            self.preferences.favorites.push(product_id.to_owned());
        }
        self.persist_preferences();
    }

    fn navigation(&mut self, context: &egui::Context) {
        egui::SidePanel::left("primary_navigation")
            .resizable(false)
            .exact_width(250.0)
            .show(context, |ui| {
                ui.add_space(12.0);
                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::same(12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.label(egui::RichText::new("R").size(28.0).strong());
                            ui.vertical(|ui| {
                                ui.heading("RudyTools");
                                ui.label(egui::RichText::new("DESKTOP WORKSPACE").small().weak());
                            });
                        });
                    });
                ui.add_space(14.0);
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new("HOME").small().weak().strong());
                        ui.add_space(4.0);
                        for (page, label) in [
                            (Page::Dashboard, "⌂   Overview"),
                            (Page::Products, "▦   All products"),
                            (Page::Favorites, "☆   Favorites"),
                        ] {
                            if ui.selectable_label(self.page == page, label).clicked() {
                                self.navigate_to(page);
                            }
                        }
                        ui.add_space(12.0);
                        ui.label(egui::RichText::new("PRODUCTS").small().weak().strong());
                        ui.add_space(4.0);
                        for (page, label) in [
                            (Page::Rutex, "Rutex       Notes"),
                            (Page::Taskora, "Taskora     Tasks"),
                            (Page::Tempo, "Tempo       Focus"),
                            (Page::Daybook, "Daybook     Calendar"),
                            (Page::Ledger, "Ledger      Expenses"),
                            (Page::Pulse, "Pulse       System"),
                            (Page::Diskwise, "Diskwise    Storage"),
                            (Page::Clipnest, "Clipnest    Clipboard"),
                            (Page::Sortify, "Sortify     Organize"),
                            (Page::Seekr, "Seekr       Search"),
                            (Page::Convertly, "Convertly   Convert"),
                            (Page::Numeris, "Numeris     Calculator"),
                            (Page::Qraft, "Qraft       QR tools"),
                        ] {
                            if ui.selectable_label(self.page == page, label).clicked() {
                                self.navigate_to(page);
                            }
                        }
                    });
                ui.separator();
                if ui
                    .selectable_label(self.page == Page::Settings, "⚙   Appearance & settings")
                    .clicked()
                {
                    self.page = Page::Settings;
                }
            });
    }

    fn top_bar(&mut self, context: &egui::Context) {
        if context.input(|input| input.modifiers.command && input.key_pressed(egui::Key::K)) {
            self.page = Page::Products;
            context
                .memory_mut(|memory| memory.request_focus(egui::Id::new("global_product_search")));
        }
        egui::TopBottomPanel::top("top_bar").show(context, |ui| {
            ui.add_space(7.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("WORKSPACE  /").small().weak());
                ui.heading(self.page.title());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let response = ui.add_sized(
                        [310.0, 32.0],
                        egui::TextEdit::singleline(&mut self.search)
                            .id(egui::Id::new("global_product_search"))
                            .hint_text("Search products  ·  Ctrl+K"),
                    );
                    if response.changed() && !self.search.trim().is_empty() {
                        self.page = Page::Products;
                    }
                });
            });
            ui.add_space(7.0);
        });
    }

    fn content(&mut self, context: &egui::Context) {
        egui::CentralPanel::default().show(context, |ui| match self.page {
            Page::Dashboard => self.dashboard(ui),
            Page::Rutex => match &mut self.rutex {
                Ok(workspace) => workspace.ui(context, ui),
                Err(error) => {
                    ui.heading("Rutex could not open its local notes");
                    ui.colored_label(egui::Color32::DARK_RED, error);
                    ui.label("Your notes have not been changed.");
                }
            },
            Page::Taskora => match &mut self.taskora {
                Ok(workspace) => workspace.ui(context, ui),
                Err(error) => {
                    ui.heading("Taskora could not open its local tasks");
                    ui.colored_label(egui::Color32::DARK_RED, error);
                }
            },
            Page::Tempo => self.tempo.ui(context, ui),
            Page::Daybook => match &mut self.daybook {
                Ok(workspace) => workspace.ui(context, ui),
                Err(error) => {
                    ui.heading("Daybook could not open its local calendar");
                    ui.colored_label(egui::Color32::DARK_RED, error);
                }
            },
            Page::Ledger => match &mut self.ledger {
                Ok(workspace) => workspace.ui(context, ui),
                Err(error) => {
                    ui.heading("Ledger could not open its local expenses");
                    ui.colored_label(egui::Color32::DARK_RED, error);
                }
            },
            Page::Convertly => self.convertly.ui(context, ui),
            Page::Numeris => self.numeris.ui(context, ui),
            Page::Pulse => self.pulse.ui(context, ui),
            Page::Diskwise => self.diskwise.ui(context, ui),
            Page::Clipnest => self.clipnest.ui(context, ui),
            Page::Sortify => self.sortify.ui(context, ui),
            Page::Seekr => self.seekr.ui(context, ui),
            Page::Qraft => self.qraft.ui(context, ui),
            Page::Products => self.product_library(ui),
            Page::Favorites => self.favorites(ui),
            Page::Settings => self.settings(ui, context),
        });
    }

    fn dashboard(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.label(egui::RichText::new("YOUR DESKTOP").small().weak().strong());
        ui.heading(egui::RichText::new("A little more focus.").size(30.0));
        ui.label("Your tools, notes, and everyday workflows in one local workspace.");
        ui.add_space(20.0);

        ui.horizontal_wrapped(|ui| {
            stat_card(ui, "13", "Products", "Independent workspaces");
            stat_card(
                ui,
                &self.preferences.favorites.len().to_string(),
                "Favorites",
                "Your pinned tools",
            );
            stat_card(
                ui,
                &self.preferences.recently_used.len().to_string(),
                "Recent",
                "Quickly pick up again",
            );
        });

        ui.add_space(22.0);
        ui.horizontal(|ui| {
            ui.heading("Jump back in");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Browse all products  →").clicked() {
                    self.page = Page::Products;
                }
            });
        });
        ui.add_space(8.0);
        let recents = self.preferences.recently_used.clone();
        if recents.is_empty() {
            ui.horizontal(|ui| {
                for (page, label) in [
                    (Page::Rutex, "Rutex · Notes"),
                    (Page::Taskora, "Taskora · Tasks"),
                    (Page::Tempo, "Tempo · Focus timer"),
                ] {
                    if ui.button(label).clicked() {
                        self.navigate_to(page);
                    }
                }
            });
        } else {
            ui.horizontal_wrapped(|ui| {
                for id in recents {
                    if let Some(product) = product_catalog()
                        .into_iter()
                        .find(|item| item.id.as_str() == id)
                    {
                        if ui.button(format!("{}  →", product.name)).clicked() {
                            if let Some(page) = Page::for_product(&id) {
                                self.navigate_to(page);
                            }
                        }
                    }
                }
            });
        }

        ui.add_space(22.0);
        ui.heading("Your favorites");
        let favorites = self.preferences.favorites.clone();
        if favorites.is_empty() {
            ui.label("Pin products from the library to build your own quick-launch row.");
        } else {
            ui.horizontal_wrapped(|ui| {
                for id in favorites {
                    if let Some(product) = product_catalog()
                        .into_iter()
                        .find(|item| item.id.as_str() == id)
                    {
                        if ui.button(format!("★  {}", product.name)).clicked() {
                            if let Some(page) = Page::for_product(&id) {
                                self.navigate_to(page);
                            }
                        }
                    }
                }
            });
        }
    }

    fn product_library(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.label(egui::RichText::new("THE TOOLKIT").small().weak().strong());
        ui.heading(egui::RichText::new("Product library").size(28.0));
        ui.label("Thirteen focused tools. Search, filter, and make the workspace yours.");
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            let categories = [
                (None, "All"),
                (Some(ProductCategory::Productivity), "Productivity"),
                (Some(ProductCategory::System), "System"),
                (Some(ProductCategory::PersonalManagement), "Personal"),
                (Some(ProductCategory::Organization), "Organization"),
                (Some(ProductCategory::Utilities), "Utilities"),
            ];
            for (category, label) in categories {
                if ui
                    .selectable_label(self.catalog_category == category, label)
                    .clicked()
                {
                    self.catalog_category = category;
                }
            }
        });
        let query = self.search.trim().to_lowercase();
        let matches: Vec<_> = product_catalog()
            .into_iter()
            .filter(|product| {
                self.catalog_category
                    .is_none_or(|category| product.category == category)
                    && (query.is_empty()
                        || product.name.to_lowercase().contains(&query)
                        || product.description.to_lowercase().contains(&query))
            })
            .collect();

        if matches.is_empty() {
            empty_state(
                ui,
                "No matching products",
                "Try another product name or description.",
            );
        } else {
            egui::Grid::new("product_catalog")
                .num_columns(2)
                .spacing([16.0, 16.0])
                .show(ui, |ui| {
                    for row in matches.chunks(2) {
                        for product in row {
                            let id = product.id.as_str().to_owned();
                            let is_favorite = self.preferences.favorites.contains(&id);
                            match product_card(ui, product, is_favorite) {
                                Some(CatalogAction::Open(product_id)) => {
                                    if let Some(page) = Page::for_product(&product_id) {
                                        self.navigate_to(page);
                                    }
                                }
                                Some(CatalogAction::ToggleFavorite(product_id)) => {
                                    self.toggle_favorite(&product_id);
                                }
                                None => {}
                            }
                        }
                        if row.len() == 1 {
                            ui.label("");
                        }
                        ui.end_row();
                    }
                });
        }
    }

    fn favorites(&mut self, ui: &mut egui::Ui) {
        ui.add_space(18.0);
        ui.heading("Favorites");
        ui.add_space(12.0);
        let favorites = self.preferences.favorites.clone();
        if favorites.is_empty() {
            empty_state(
                ui,
                "No favorites yet",
                "Pin products from the product library.",
            );
        }
        for id in favorites {
            let Some(product) = product_catalog()
                .into_iter()
                .find(|item| item.id.as_str() == id)
            else {
                continue;
            };
            ui.horizontal(|ui| {
                ui.label(&product.name);
                if product.availability == ProductAvailability::Available
                    && ui.button("Open").clicked()
                {
                    if let Some(page) = Page::for_product(&id) {
                        self.navigate_to(page);
                    }
                }
                if ui.button("Remove favorite").clicked() {
                    self.toggle_favorite(&id);
                }
            });
        }
    }

    fn settings(&mut self, ui: &mut egui::Ui, context: &egui::Context) {
        ui.add_space(18.0);
        ui.label(egui::RichText::new("MAKE IT YOURS").small().weak().strong());
        ui.heading(egui::RichText::new("Appearance").size(28.0));
        ui.label("Tune color, typography, and spacing. Your choices are saved on this device.");
        ui.add_space(14.0);

        let mut changed = false;
        ui.columns(2, |columns| {
            columns[0].group(|ui| {
                ui.heading("Theme");
                ui.label("Choose a light or dark workspace.");
                let mut selected = self.preferences.theme;
                egui::ComboBox::from_id_salt("theme_preference")
                    .selected_text(selected.label())
                    .show_ui(ui, |ui| {
                        for theme in [
                            ThemePreference::System,
                            ThemePreference::Light,
                            ThemePreference::Dark,
                        ] {
                            ui.selectable_value(&mut selected, theme, theme.label());
                        }
                    });
                if selected != self.preferences.theme {
                    self.preferences.theme = selected;
                    changed = true;
                }

                ui.add_space(12.0);
                ui.heading("Layout density");
                let mut density = self.preferences.density;
                ui.horizontal(|ui| {
                    for option in [UiDensity::Comfortable, UiDensity::Compact] {
                        ui.selectable_value(&mut density, option, option.label());
                    }
                });
                if density != self.preferences.density {
                    self.preferences.density = density;
                    changed = true;
                }
            });

            columns[1].group(|ui| {
                ui.heading("Typography");
                ui.label("Choose a built-in font family and comfortable reading size.");
                let mut font = self.preferences.font;
                egui::ComboBox::from_id_salt("font_family")
                    .selected_text(font.label())
                    .show_ui(ui, |ui| {
                        for option in [FontPreference::Proportional, FontPreference::Monospace] {
                            ui.selectable_value(&mut font, option, option.label());
                        }
                    });
                if font != self.preferences.font {
                    self.preferences.font = font;
                    changed = true;
                }

                let size_response = ui.add(
                    egui::Slider::new(&mut self.preferences.font_size, 12..=24)
                        .text("Text size")
                        .suffix(" pt"),
                );
                changed |= size_response.changed();
                ui.label(
                    egui::RichText::new("Aa  The quick brown fox jumps over the lazy dog.")
                        .size(f32::from(self.preferences.font_size)),
                );
            });
        });

        ui.add_space(14.0);
        ui.group(|ui| {
            ui.heading("Accent color");
            ui.label("Pick a color or enter a six-digit hex value.");
            ui.horizontal(|ui| {
                let mut accent = parse_accent(&self.accent_input)
                    .unwrap_or_else(|| egui::Color32::from_rgb(156, 112, 62));
                let picker = egui::color_picker::color_edit_button_srgba(
                    ui,
                    &mut accent,
                    egui::color_picker::Alpha::Opaque,
                );
                if picker.changed() {
                    self.accent_input = format_accent(accent);
                    self.preferences.accent_color = Some(self.accent_input.clone());
                    changed = true;
                }
                ui.add_sized(
                    [110.0, 28.0],
                    egui::TextEdit::singleline(&mut self.accent_input).hint_text("#RRGGBB"),
                );
                if ui.button("Apply").clicked() {
                    if parse_accent(&self.accent_input).is_some() {
                        self.preferences.accent_color = Some(self.accent_input.clone());
                        changed = true;
                        self.preferences_error = None;
                    } else {
                        self.preferences_error =
                            Some("Accent must be a six-digit #RRGGBB color.".to_owned());
                    }
                }
            });
            ui.horizontal(|ui| {
                for (name, color) in [
                    ("Warm", egui::Color32::from_rgb(156, 112, 62)),
                    ("Leaf", egui::Color32::from_rgb(73, 132, 95)),
                    ("Coral", egui::Color32::from_rgb(191, 93, 73)),
                    ("Indigo", egui::Color32::from_rgb(105, 105, 160)),
                ] {
                    if ui
                        .add(
                            egui::Button::new(name)
                                .fill(color)
                                .stroke(egui::Stroke::new(1.0_f32, color)),
                        )
                        .clicked()
                    {
                        self.accent_input = format_accent(color);
                        self.preferences.accent_color = Some(self.accent_input.clone());
                        changed = true;
                        self.preferences_error = None;
                    }
                }
            });
        });

        if changed {
            self.apply_theme(context);
            self.persist_preferences();
        }
        if let Some(error) = &self.preferences_error {
            ui.add_space(8.0);
            ui.colored_label(egui::Color32::from_rgb(190, 65, 55), error);
        }
    }
}

impl eframe::App for RudyToolsApp {
    fn update(&mut self, context: &egui::Context, _frame: &mut eframe::Frame) {
        self.navigation(context);
        self.top_bar(context);
        self.content(context);
    }
}

impl Page {
    fn title(self) -> &'static str {
        match self {
            Self::Dashboard => "Dashboard",
            Self::Rutex => "Rutex",
            Self::Taskora => "Taskora",
            Self::Tempo => "Tempo",
            Self::Daybook => "Daybook",
            Self::Ledger => "Ledger",
            Self::Convertly => "Convertly",
            Self::Numeris => "Numeris",
            Self::Pulse => "Pulse",
            Self::Diskwise => "Diskwise",
            Self::Clipnest => "Clipnest",
            Self::Sortify => "Sortify",
            Self::Seekr => "Seekr",
            Self::Qraft => "Qraft",
            Self::Products => "Product library",
            Self::Favorites => "Favorites",
            Self::Settings => "Settings",
        }
    }

    fn product_id(self) -> Option<&'static str> {
        match self {
            Self::Rutex => Some("rutex"),
            Self::Taskora => Some("taskora"),
            Self::Tempo => Some("tempo"),
            Self::Daybook => Some("daybook"),
            Self::Ledger => Some("ledger"),
            Self::Convertly => Some("convertly"),
            Self::Numeris => Some("numeris"),
            Self::Pulse => Some("pulse"),
            Self::Diskwise => Some("diskwise"),
            Self::Clipnest => Some("clipnest"),
            Self::Sortify => Some("sortify"),
            Self::Seekr => Some("seekr"),
            Self::Qraft => Some("qraft"),
            _ => None,
        }
    }

    fn for_product(id: &str) -> Option<Self> {
        match id {
            "rutex" => Some(Self::Rutex),
            "taskora" => Some(Self::Taskora),
            "tempo" => Some(Self::Tempo),
            "daybook" => Some(Self::Daybook),
            "ledger" => Some(Self::Ledger),
            "convertly" => Some(Self::Convertly),
            "numeris" => Some(Self::Numeris),
            "pulse" => Some(Self::Pulse),
            "diskwise" => Some(Self::Diskwise),
            "clipnest" => Some(Self::Clipnest),
            "sortify" => Some(Self::Sortify),
            "seekr" => Some(Self::Seekr),
            "qraft" => Some(Self::Qraft),
            _ => None,
        }
    }
}

fn stat_card(ui: &mut egui::Ui, value: &str, title: &str, detail: &str) {
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(180.0);
            ui.label(egui::RichText::new(value).size(28.0).strong());
            ui.label(egui::RichText::new(title).strong());
            ui.label(detail);
        });
}

fn empty_state(ui: &mut egui::Ui, title: &str, detail: &str) {
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(20))
        .show(ui, |ui| {
            ui.set_min_width(360.0);
            ui.label(egui::RichText::new(title).strong());
            ui.label(detail);
        });
}

fn product_card(
    ui: &mut egui::Ui,
    product: &ProductDescriptor,
    is_favorite: bool,
) -> Option<CatalogAction> {
    let mut action = None;
    egui::Frame::group(ui.style())
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_min_width(280.0);
            ui.horizontal(|ui| {
                ui.heading(&product.name);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(category_label(product.category))
                            .small()
                            .weak(),
                    );
                });
            });
            ui.add_space(4.0);
            ui.label(&product.description);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if product.availability == ProductAvailability::Available
                    && ui.button(format!("Open {}", product.name)).clicked()
                {
                    action = Some(CatalogAction::Open(product.id.as_str().to_owned()));
                }
                if ui
                    .button(if is_favorite { "★ Pinned" } else { "☆ Pin" })
                    .clicked()
                {
                    action = Some(CatalogAction::ToggleFavorite(
                        product.id.as_str().to_owned(),
                    ));
                }
            });
        });
    action
}

fn category_label(category: ProductCategory) -> &'static str {
    match category {
        ProductCategory::Productivity => "Productivity",
        ProductCategory::System => "System",
        ProductCategory::PersonalManagement => "Personal",
        ProductCategory::Organization => "Organization",
        ProductCategory::Utilities => "Utilities",
    }
}

fn rutex_data_path() -> Option<PathBuf> {
    rudy_platform::user_data_dir().map(|directory| directory.join("rutex").join("notes.json"))
}

fn taskora_data_path() -> Option<PathBuf> {
    rudy_platform::user_data_dir().map(|directory| directory.join("taskora").join("tasks.json"))
}

fn product_data_path(product: &str, filename: &str) -> Option<PathBuf> {
    rudy_platform::user_data_dir().map(|directory| directory.join(product).join(filename))
}

fn parse_accent(value: &str) -> Option<egui::Color32> {
    let value = value.strip_prefix('#')?;
    if value.len() != 6 {
        return None;
    }
    let red = u8::from_str_radix(&value[0..2], 16).ok()?;
    let green = u8::from_str_radix(&value[2..4], 16).ok()?;
    let blue = u8::from_str_radix(&value[4..6], 16).ok()?;
    Some(egui::Color32::from_rgb(red, green, blue))
}

fn format_accent(color: egui::Color32) -> String {
    format!("#{:02X}{:02X}{:02X}", color.r(), color.g(), color.b())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_icon_is_a_square_image() {
        let icon = image::load_from_memory(include_bytes!("../assets/favicon.ico"))
            .expect("embedded desktop icon should be a valid image");
        assert_eq!(icon.width(), icon.height());
    }

    #[test]
    fn accent_parser_accepts_only_six_digit_hex_colors() {
        assert_eq!(
            parse_accent("#A17B45"),
            Some(egui::Color32::from_rgb(161, 123, 69))
        );
        assert!(parse_accent("A17B45").is_none());
        assert!(parse_accent("#GG0000").is_none());
        assert!(parse_accent("#123").is_none());
        assert_eq!(
            format_accent(egui::Color32::from_rgb(161, 123, 69)),
            "#A17B45"
        );
    }
}
