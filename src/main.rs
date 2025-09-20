use eframe::egui;
use rusqlite::{Connection, Result as SqlResult};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone)]
struct Note {
    id: String,
    title: String,
    content: String,
    category: String,
}

#[derive(Serialize, Deserialize)]
struct AppData {
    notes: HashMap<String, Note>,
    categories: Vec<String>,
}

impl Default for AppData {
    fn default() -> Self {
        Self {
            notes: HashMap::new(),
            categories: vec!["General".to_string(), "Work".to_string(), "Personal".to_string()],
        }
    }
}

struct Database {
    conn: Connection,
}

impl Database {
    fn new() -> SqlResult<Self> {
        let conn = Connection::open("notes.db")?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS categories (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                name TEXT UNIQUE NOT NULL
            )",
            [],
        )?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS notes (
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                content TEXT NOT NULL,
                category TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )",
            [],
        )?;

        Ok(Database { conn })
    }

    fn load_categories(&self) -> SqlResult<Vec<String>> {
        let mut stmt = self.conn.prepare("SELECT name FROM categories ORDER BY name")?;
        let rows = stmt.query_map([], |row| {
            Ok(row.get::<_, String>(0)?)
        })?;

        let mut categories = Vec::new();
        for category in rows {
            categories.push(category?);
        }

        if categories.is_empty() {
            self.add_category("General")?;
            self.add_category("Work")?;
            self.add_category("Personal")?;
            categories = vec!["General".to_string(), "Work".to_string(), "Personal".to_string()];
        }

        Ok(categories)
    }

    fn load_notes(&self) -> SqlResult<HashMap<String, Note>> {
        let mut stmt = self.conn.prepare("SELECT id, title, content, category FROM notes")?;
        let rows = stmt.query_map([], |row| {
            Ok(Note {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
                category: row.get(3)?,
            })
        })?;

        let mut notes = HashMap::new();
        for note in rows {
            let note = note?;
            notes.insert(note.id.clone(), note);
        }

        Ok(notes)
    }

    fn add_category(&self, name: &str) -> SqlResult<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO categories (name) VALUES (?1)",
            [name],
        )?;
        Ok(())
    }

    fn update_category(&self, old_name: &str, new_name: &str) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE categories SET name = ?1 WHERE name = ?2",
            [new_name, old_name],
        )?;
        self.conn.execute(
            "UPDATE notes SET category = ?1 WHERE category = ?2",
            [new_name, old_name],
        )?;
        Ok(())
    }

    fn delete_category(&self, name: &str) -> SqlResult<()> {
        self.conn.execute(
            "UPDATE notes SET category = 'General' WHERE category = ?1",
            [name],
        )?;
        self.conn.execute(
            "DELETE FROM categories WHERE name = ?1",
            [name],
        )?;
        Ok(())
    }

    fn save_note(&self, note: &Note) -> SqlResult<()> {
        self.conn.execute(
            "INSERT OR REPLACE INTO notes (id, title, content, category, updated_at)
             VALUES (?1, ?2, ?3, ?4, CURRENT_TIMESTAMP)",
            [&note.id, &note.title, &note.content, &note.category],
        )?;
        Ok(())
    }

    fn delete_note(&self, id: &str) -> SqlResult<()> {
        self.conn.execute("DELETE FROM notes WHERE id = ?1", [id])?;
        Ok(())
    }
}

struct NoteApp {
    db: Database,
    data: AppData,
    selected_note_id: Option<String>,
    selected_category: String,
    new_note_title: String,
    new_category_name: String,
    show_new_category_dialog: bool,
    editing_category: Option<String>,
    edit_category_name: String,
}

impl Default for NoteApp {
    fn default() -> Self {
        let db = Database::new().expect("Failed to initialize database");
        let categories = db.load_categories().unwrap_or_default();
        let notes = db.load_notes().unwrap_or_default();

        Self {
            db,
            data: AppData { notes, categories },
            selected_note_id: None,
            selected_category: "All".to_string(),
            new_note_title: String::new(),
            new_category_name: String::new(),
            show_new_category_dialog: false,
            editing_category: None,
            edit_category_name: String::new(),
        }
    }
}

impl eframe::App for NoteApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::LEFT), |ui| {
                    ui.add_space(10.0);

                    ui.heading(egui::RichText::new("📝 Notes").color(egui::Color32::from_rgb(100, 149, 237)));
                    ui.separator();

                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("Categories").color(egui::Color32::LIGHT_BLUE));

                    if ui.button(egui::RichText::new("+ New Category").color(egui::Color32::GREEN)).clicked() {
                        self.show_new_category_dialog = true;
                    }

                    ui.add_space(5.0);

                    if ui.selectable_label(self.selected_category == "All", "📁 All").clicked() {
                        self.selected_category = "All".to_string();
                    }

                    for category in &self.data.categories.clone() {
                        ui.horizontal(|ui| {
                            if self.editing_category.as_ref() == Some(category) {
                                ui.text_edit_singleline(&mut self.edit_category_name);
                                if ui.button("✓").clicked() {
                                    if !self.edit_category_name.is_empty() && self.edit_category_name != *category {
                                        if let Ok(()) = self.db.update_category(category, &self.edit_category_name) {
                                            if let Some(index) = self.data.categories.iter().position(|c| c == category) {
                                                self.data.categories[index] = self.edit_category_name.clone();
                                            }
                                            if self.selected_category == *category {
                                                self.selected_category = self.edit_category_name.clone();
                                            }
                                            self.data.notes = self.db.load_notes().unwrap_or_default();
                                        }
                                    }
                                    self.editing_category = None;
                                    self.edit_category_name.clear();
                                }
                                if ui.button("✗").clicked() {
                                    self.editing_category = None;
                                    self.edit_category_name.clear();
                                }
                            } else {
                                let response = ui.selectable_label(self.selected_category == *category, format!("📂 {}", category));
                                if response.clicked() {
                                    self.selected_category = category.clone();
                                }
                                response.context_menu(|ui| {
                                    if ui.button("✏️ Edit").clicked() {
                                        self.editing_category = Some(category.clone());
                                        self.edit_category_name = category.clone();
                                        ui.close_menu();
                                    }
                                    if ui.button("🗑️ Delete").clicked() {
                                        if category != "General" {
                                            if let Ok(()) = self.db.delete_category(category) {
                                                self.data.categories.retain(|c| c != category);
                                                if self.selected_category == *category {
                                                    self.selected_category = "All".to_string();
                                                }
                                                self.data.notes = self.db.load_notes().unwrap_or_default();
                                            }
                                        }
                                        ui.close_menu();
                                    }
                                });
                            }
                        });
                    }

                    ui.add_space(15.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.label(egui::RichText::new("Notes").color(egui::Color32::LIGHT_BLUE));

                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut self.new_note_title);
                        if ui.button(egui::RichText::new("+ Add").color(egui::Color32::GREEN)).clicked() && !self.new_note_title.is_empty() {
                            let id = uuid::Uuid::new_v4().to_string();
                            let note = Note {
                                id: id.clone(),
                                title: self.new_note_title.clone(),
                                content: String::new(),
                                category: if self.selected_category == "All" { "General".to_string() } else { self.selected_category.clone() },
                            };
                            if let Ok(()) = self.db.save_note(&note) {
                                self.data.notes.insert(id.clone(), note);
                                self.selected_note_id = Some(id);
                            }
                            self.new_note_title.clear();
                        }
                    });

                    ui.add_space(10.0);

                    let notes_to_show: Vec<_> = self.data.notes.values()
                        .filter(|note| self.selected_category == "All" || note.category == self.selected_category)
                        .cloned()
                        .collect();

                    let mut note_to_delete = None;

                    for note in notes_to_show {
                        let is_selected = self.selected_note_id.as_ref() == Some(&note.id);
                        let response = ui.selectable_label(is_selected, format!("📄 {}", note.title));
                        if response.clicked() {
                            self.selected_note_id = Some(note.id.clone());
                        }
                        response.context_menu(|ui| {
                            if ui.button("🗑️ Delete Note").clicked() {
                                note_to_delete = Some(note.id.clone());
                                ui.close_menu();
                            }
                        });
                    }

                    if let Some(note_id) = note_to_delete {
                        if let Ok(()) = self.db.delete_note(&note_id) {
                            self.data.notes.remove(&note_id);
                            if self.selected_note_id.as_ref() == Some(&note_id) {
                                self.selected_note_id = None;
                            }
                        }
                    }
                });
            });

        if self.show_new_category_dialog {
            egui::Window::new("New Category")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Category name:");
                    ui.text_edit_singleline(&mut self.new_category_name);
                    ui.horizontal(|ui| {
                        if ui.button("Create").clicked() && !self.new_category_name.is_empty() {
                            if let Ok(()) = self.db.add_category(&self.new_category_name) {
                                self.data.categories.push(self.new_category_name.clone());
                            }
                            self.new_category_name.clear();
                            self.show_new_category_dialog = false;
                        }
                        if ui.button("Cancel").clicked() {
                            self.new_category_name.clear();
                            self.show_new_category_dialog = false;
                        }
                    });
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            if let Some(note_id) = &self.selected_note_id.clone() {
                let mut delete_note = false;
                let mut note_content = String::new();
                let mut note_title = String::new();
                let mut note_category = String::new();

                if let Some(note) = self.data.notes.get(note_id) {
                    note_content = note.content.clone();
                    note_title = note.title.clone();
                    note_category = note.category.clone();
                }

                ui.add_space(10.0);

                ui.horizontal(|ui| {
                    ui.heading(egui::RichText::new(&note_title).color(egui::Color32::from_rgb(70, 130, 180)));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.button(egui::RichText::new("🗑️ Delete").color(egui::Color32::RED)).clicked() {
                            delete_note = true;
                        }
                    });
                });

                ui.separator();
                ui.add_space(10.0);

                ui.label(format!("Category: {}", note_category));
                ui.add_space(10.0);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    let text_edit = egui::TextEdit::multiline(&mut note_content)
                        .desired_width(ui.available_width())
                        .font(egui::TextStyle::Body);

                    let response = ui.add_sized(
                        [ui.available_width(), ui.available_height() - 50.0],
                        text_edit
                    );

                    if response.changed() {
                        if let Some(note) = self.data.notes.get_mut(note_id) {
                            note.content = note_content.clone();
                            let _ = self.db.save_note(note);
                        }
                    }
                });

                if let Some(note) = self.data.notes.get_mut(note_id) {
                    note.content = note_content;
                }

                if delete_note {
                    if let Ok(()) = self.db.delete_note(note_id) {
                        self.data.notes.remove(note_id);
                        self.selected_note_id = None;
                    }
                }
            } else {
                ui.vertical_centered(|ui| {
                    ui.add_space(100.0);
                    ui.heading(egui::RichText::new("Welcome to Your Notes! 📝").color(egui::Color32::from_rgb(100, 149, 237)));
                    ui.add_space(20.0);
                    ui.label(egui::RichText::new("Select a note from the sidebar or create a new one").color(egui::Color32::GRAY));
                    ui.add_space(10.0);
                    ui.label(egui::RichText::new("All changes are automatically saved to the database").color(egui::Color32::GRAY));
                });
            }
        });
    }
}

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };

    eframe::run_native(
        "📝 Colorful Notes",
        options,
        Box::new(|_cc| Box::new(NoteApp::default())),
    )
}
