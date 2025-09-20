# 📝 Rust Notes App

A modern, intuitive note-taking application built with Rust and egui, featuring automatic SQLite database persistence and a clean, user-friendly interface.
<img width="777" height="496" alt="Screenshot 2025-09-19 at 6 02 38 PM" src="https://github.com/user-attachments/assets/5572cfca-eacb-4829-894f-713e6eacae38" />


## ✨ Features

### 📁 **Category Management**
- Create custom categories for organizing your notes
- Right-click any category to edit or delete it
- Inline editing with confirmation/cancel buttons
- Protected "General" category (cannot be deleted)
- All category changes sync automatically to database

### 📄 **Note Management**
- Create notes with custom titles
- Rich text editing with automatic saving
- Right-click notes in sidebar to delete them
- Real-time auto-save as you type
- Notes are automatically assigned to selected category

### 🗄️ **Database Persistence**
- Automatic SQLite database creation (`notes.db`)
- All notes and categories persist between app sessions
- No manual saving required - everything saves automatically
- Database schema handles timestamps for created/updated tracking

### 🎨 **User Interface**
- Clean, colorful interface with emoji icons
- Resizable sidebar for easy navigation
- Context menus for quick actions
- Welcome screen with helpful instructions
- Responsive design that adapts to window size

## 🚀 Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (latest stable version)
- Git (for cloning the repository)

### Installation

1. **Clone the repository:**
   ```bash
   git clone https://github.com/lalomorales22/rust-note-app.git
   cd rust-note-app
   ```

2. **Build the project:**
   ```bash
   cargo build
   ```

3. **Run the application:**
   ```bash
   cargo run
   ```

The app will automatically create a `notes.db` SQLite database file in the project directory on first run.

> **Note:** You may see a harmless macOS warning like `error messaging the mach port for IMKCFRunLoopWakeUpReliable` - this can be safely ignored and doesn't affect app functionality.

## 🎯 Usage

### Creating Notes
1. Select a category from the left sidebar (or "All" to view all notes)
2. Type a note title in the text field and click **"+ Add"**
3. Start typing in the main editor - changes save automatically

### Managing Categories
1. Click **"+ New Category"** to create a new category
2. **Right-click** any category to access edit/delete options
3. Use the ✓/✗ buttons when editing category names

### Managing Notes
1. **Click** any note in the sidebar to open it
2. **Right-click** any note to delete it
3. All content changes are saved automatically as you type

## 🏗️ Project Structure

```
note-app/
├── src/
│   └── main.rs          # Main application code
├── Cargo.toml           # Project dependencies and metadata
├── README.md           # This file
└── notes.db            # SQLite database (created automatically)
```

## 🔧 Dependencies

- **[eframe](https://github.com/emilk/egui/tree/master/crates/eframe)** - Cross-platform GUI framework
- **[egui](https://github.com/emilk/egui)** - Immediate mode GUI library
- **[rusqlite](https://github.com/rusqlite/rusqlite)** - SQLite database interface
- **[serde](https://serde.rs/)** - Serialization framework
- **[uuid](https://github.com/uuid-rs/uuid)** - UUID generation for unique note IDs
- **[chrono](https://github.com/chronotope/chrono)** - Date and time handling

## 📊 Database Schema

### Categories Table
```sql
CREATE TABLE categories (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL
);
```

### Notes Table
```sql
CREATE TABLE notes (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    content TEXT NOT NULL,
    category TEXT NOT NULL,
    created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
);
```

## 🎨 Customization

The app uses a colorful theme with:
- **Blue tones** for headers and navigation
- **Green accents** for creation buttons
- **Red accents** for delete actions
- **Emoji icons** for visual clarity

Colors and styling can be customized by modifying the `egui::RichText` configurations in `src/main.rs`.

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add some amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📝 License

This project is open source and available under the [MIT License](LICENSE).

## 🙏 Acknowledgments

- Built with [egui](https://github.com/emilk/egui) - An amazing immediate mode GUI for Rust
- Uses [rusqlite](https://github.com/rusqlite/rusqlite) for reliable SQLite integration
- Inspired by modern note-taking applications with a focus on simplicity

---

**Happy note-taking! 📝✨**
