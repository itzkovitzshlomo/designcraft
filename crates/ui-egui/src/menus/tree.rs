use super::bar::{Pick, row_label};
use super::state::{checked, menu_enabled, shortcut_label};
use super::tables::{MENUS, WORKSPACES};
use super::ui_commands::shown;
use super::{DesignApp, Item, Value, cmd_item, json};

pub(super) fn parse_entries(entries: &[&str]) -> Vec<Item> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < entries.len() {
        let e = entries[i];
        i += 1;
        if e == "-" {
            out.push(Item::Sep);
        } else if let Some(name) = e.strip_prefix('>') {
            // Find the matching `<` (submenus nest).
            let start = i;
            let mut depth = 1;
            while i < entries.len() {
                if entries[i].starts_with('>') {
                    depth += 1;
                } else if entries[i] == "<" {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                i += 1;
            }
            let sub = parse_entries(&entries[start..i]);
            i += 1;
            out.push(Item::Sub(name.to_string(), sub));
        } else if e == "ui:window.panel" {
            let items = crate::dock::DOCK_TABS
                .iter()
                .chain(crate::dock::ICON_PANELS)
                .chain(crate::dock::FLOATING_PANELS)
                .filter(|(id, _, _)| chotam_panel_visible(id))
                .map(|(id, label, _)| Item::Cmd { label: label.to_string(), id: "window.panel".into(), params: json!({"panel": id}), shortcut: None })
                .collect();
            out.push(Item::Sub("Panels".into(), items));
        } else if e == "ui:window.workspace" {
            // Shown as InDesign's "[Essentials]"; Reset names the current workspace (see `menu_items`).
            let mut items: Vec<Item> = WORKSPACES
                .iter()
                .map(|w| Item::Cmd { label: w.to_string(), id: "window.workspace".into(), params: json!({"name": w}), shortcut: None })
                .collect();
            items.push(Item::Sep);
            items.push(cmd_item("window.resetWorkspace", Value::Null));
            items.push(cmd_item("window.newWorkspace", Value::Null));
            out.push(Item::Sub("Workspace".into(), items));
        } else if e == "ui:window.brightness" {
            let items = crate::theme::Brightness::ALL
                .iter()
                .map(|b| Item::Cmd {
                    label: b.label().to_string(),
                    id: "window.brightness".into(),
                    params: json!({"brightness": b.id()}),
                    shortcut: None,
                })
                .collect();
            out.push(Item::Sub("Interface Color Theme".into(), items));
        } else {
            let (_, id) = e.split_once(':').unwrap_or(("cmd", e));
            // `id|Label|{params}`: a fixed-parameter variant of a command.
            let mut parts = id.splitn(3, '|');
            let id = parts.next().unwrap_or(id);
            match (parts.next(), parts.next().and_then(|j| serde_json::from_str::<Value>(j).ok())) {
                (Some(label), Some(params)) => {
                    let mut it = cmd_item(id, params);
                    if let Item::Cmd { label: l, .. } = &mut it {
                        *l = label.to_string();
                    }
                    out.push(it);
                }
                _ => out.push(cmd_item(id, Value::Null)),
            }
        }
    }
    out
}

/// The whole menu tree (InDesign order).
/// The CHOTAM product surface is intentionally narrower than the upstream DesignCraft menu.
/// Keep the underlying engine commands available to document operations and automation; this filter
/// only removes unrelated entries from the end-user menus and panel/workspace pickers.
fn chotam_item_visible(menu: &str, id: &str, params: &Value) -> bool {
    if id == "window.panel" {
        let panel = params.get("panel").and_then(Value::as_str).unwrap_or("");
        return chotam_panel_visible(panel);
    }
    if id == "window.workspace" {
        let name = params.get("name").and_then(Value::as_str).unwrap_or("");
        return matches!(name, "Book" | "Typography" | "Printing and Proofing");
    }

    // Tzura is a book-composition application, not a general-purpose design suite.
    // These commands are intentionally absent from both menus and Quick Apply.
    if matches!(
        id,
        "app.menus"
            | "app.exportEpub" | "app.exportFixedEpub" | "app.exportHtml" | "app.exportPptx"
            | "app.exportXml" | "app.exportInteractivePdf" | "app.printBooklet"
            | "app.exportBatch" | "app.exportPng" | "app.exportImages"
            | "app.openPackageFolder" | "app.packageDialog" | "app.saveCopyDialog"
            | "app.exportIdml" | "app.exportInCopy" | "app.qrCode" | "app.contactSheetDialog"
            | "snippet.export" | "layout.adjust" | "app.placeAndLink" | "app.alternateLayoutOptions"
            | "layout.createAlternate" | "object.caption" | "object.clippingPath"
            | "object.clippingPathOptions" | "flex.add" | "flex.convert" | "flex.remove"
            | "object.pathfinder" | "object.exportOptions"
            | "type.createOutlines" | "type.fillWithPlaceholder"
            | "type.tateChuYoko" | "app.rubyDialog" | "type.kenten" | "type.warichu"
            | "math.insert" | "changes.track" | "changes.acceptAll" | "changes.rejectAll"
            | "note.new" | "note.convertFromText" | "note.previous" | "note.next" | "endnote.insert"
            | "type.pathOptions" | "app.flattener" | "view.flattenerPreview"
            | "view.togglePresentation" | "edit.transparencyBlendSpace" | "app.colorSettings"
            | "app.palette" | "app.keyboardShortcuts"
    ) {
        return false;
    }

    // User-defined workspaces and the workspace editor are deliberately not exposed.
    if matches!(
        id,
        "window.newWorkspace" | "window.deleteWorkspace"
            | "window.workspace.new" | "window.workspace.delete"
    ) {
        return false;
    }

    if menu == "Help" && matches!(id, "help.discord" | "help.appPage" | "help.website" | "help.issues" | "help.github") {
        return false;
    }

    // Keep only print-relevant proof setups; paper simulation is not part of book prepress.
    if id == "view.proofSetup" {
        let target = params.get("target").and_then(Value::as_str).unwrap_or("");
        if !target.is_empty() {
            return matches!(target, "workingCmyk" | "srgb");
        }
        if params.get("simulatePaper").is_some() {
            return false;
        }
    }
    true
}

fn retain_chotam_items(items: &mut Vec<Item>, menu: &str) {
    for item in items.iter_mut() {
        if let Item::Sub(_, children) = item {
            retain_chotam_items(children, menu);
        }
    }
    items.retain(|item| match item {
        Item::Cmd { id, params, .. } => chotam_item_visible(menu, id, params),
        Item::Sub(_, children) => !children.is_empty(),
        Item::Sep => true,
    });
    let mut compact = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        if matches!(item, Item::Sep) && (compact.is_empty() || matches!(compact.last(), Some(Item::Sep))) {
            continue;
        }
        compact.push(item);
    }
    if matches!(compact.last(), Some(Item::Sep)) {
        compact.pop();
    }
    *items = compact;
}

/// Shared product-surface filter used by menus, Quick Apply and keyboard shortcuts.
pub(crate) fn chotam_command_visible(id: &str, params: &Value) -> bool {
    if !chotam_item_visible("", id, params) {
        return false;
    }
    if matches!(id, "style.paragraph.apply" | "style.character.apply" | "style.object.apply") {
        return true;
    }
    static MENU_COMMANDS: std::sync::OnceLock<std::collections::HashSet<String>> = std::sync::OnceLock::new();
    let visible = MENU_COMMANDS.get_or_init(|| {
        fn collect(items: &[Item], out: &mut std::collections::HashSet<String>) {
            for item in items {
                match item {
                    Item::Cmd { id, .. } => { out.insert(id.clone()); }
                    Item::Sub(_, children) => collect(children, out),
                    Item::Sep => {}
                }
            }
        }
        let mut out = std::collections::HashSet::new();
        for (_, items) in menu_tree() {
            collect(&items, &mut out);
        }
        out
    });
    visible.contains(id)
}
/// Panels that belong to Tzura's Hebrew book-typesetting workspace. The Object Library is
/// intentionally included: users can keep reusable ornaments, frames and decorative elements there.
pub(crate) fn chotam_panel_visible(panel: &str) -> bool {
    matches!(
        panel,
        "properties"
            | "pages"
            | "layers"
            | "paragraph"
            | "character"
            | "paragraphStyles"
            | "characterStyles"
            | "objectStyles"
            | "typography"
            | "glyphs"
            | "specialCharacters"
            | "story"
            | "storyEditor"
            | "stroke"
            | "swatches"
            | "color"
            | "align"
            | "textWrap"
            | "table"
            | "tabs"
            | "preflight"
            | "effects"
            | "library"
            | "book"
    )
}

pub(crate) fn chotam_tool_visible(tool: &str) -> bool {
    matches!(
        tool,
        "selection"
            | "directSelection"
            | "page"
            | "type"
            | "rectangleFrame"
            | "ellipseFrame"
            | "polygonFrame"
            | "rectangle"
            | "ellipse"
            | "polygon"
            | "hand"
            | "zoom"
    )
}

/// The CHOTAM menu tree: book-typesetting commands only, while the shared engine remains intact.
pub fn menu_tree() -> Vec<(&'static str, Vec<Item>)> {
    MENUS
        .iter()
        .map(|(menu, entries)| {
            let mut items = parse_entries(entries);
            retain_chotam_items(&mut items, menu);
            (*menu, items)
        })
        .filter(|(_, items)| !items.is_empty())
        .collect()
}

/// A row of the macOS application menu (the menu named after the app).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppMenuItem {
    /// Runs `command` (no parameters); `id` is the native menu item id, `label` goes through `i18n::tr`.
    Cmd {
        id: &'static str,
        label: &'static str,
        command: &'static str,
    },
    Sep,
    /// Interface language: a submenu with each UI language in its own name, the current one
    /// checked (`app.language {lang}`).
    Language,
    Services,
    Hide,
    HideOthers,
    ShowAll,
}

/// The macOS application menu. Settings… is `app.preferences`, which `native_menu_tree` leaves out of Edit.
pub const MAC_APP_MENU: &[AppMenuItem] = &[
    AppMenuItem::Cmd { id: "dc-about", label: "About Tzura", command: "help.about" },
    AppMenuItem::Cmd { id: "dc-updates", label: "Check for Updates…", command: "help.checkForUpdates" },
    AppMenuItem::Sep,
    AppMenuItem::Cmd { id: "dc-settings", label: "Settings…", command: "app.preferences" },
    AppMenuItem::Language,
    AppMenuItem::Sep,
    AppMenuItem::Services,
    AppMenuItem::Sep,
    AppMenuItem::Hide,
    AppMenuItem::HideOthers,
    AppMenuItem::ShowAll,
    AppMenuItem::Sep,
    // Not the predefined Quit: it terminates the app at once, past the unsaved-changes prompt.
    AppMenuItem::Cmd { id: "dc-quit", label: "Quit Tzura", command: "app.quit" },
];

/// A label as the macOS menu bar library takes it: it reads "&" as a mnemonic marker and drops
/// it, and shows "&&" as one "&".
pub fn native_label(label: &str) -> String {
    label.replace('&', "&&")
}

/// The menu tree for the macOS menu bar: `menu_tree` without the commands `MAC_APP_MENU` holds,
/// so each command (and its shortcut) appears once, and with the standard Window › Minimize (⌘M)
/// at the top of the Window menu.
pub fn native_menu_tree() -> Vec<(&'static str, Vec<Item>)> {
    let in_app_menu = |id: &str| MAC_APP_MENU.iter().any(|m| matches!(m, AppMenuItem::Cmd { command, .. } if *command == id));
    let mut tree = menu_tree();
    for (title, entries) in &mut tree {
        without_commands(entries, &in_app_menu);
        if *title == "Window" {
            let minimize = Item::Cmd { label: "Minimize".into(), id: "window.minimize".into(), params: Value::Null, shortcut: Some("Cmd+M") };
            entries.splice(0..0, [minimize, Item::Sep]);
        }
    }
    tree
}

/// Drops the parameterless commands `drop` matches from `entries` (recursively), then any separator
/// the removal left at an end or next to another.
fn without_commands(entries: &mut Vec<Item>, drop: &dyn Fn(&str) -> bool) {
    let before = entries.len();
    entries.retain(|e| !matches!(e, Item::Cmd { id, params, .. } if params.is_null() && drop(id)));
    for e in entries.iter_mut() {
        if let Item::Sub(_, children) = e {
            without_commands(children, drop);
        }
    }
    if entries.len() == before {
        return;
    }
    let mut tidy: Vec<Item> = Vec::with_capacity(entries.len());
    for e in entries.drain(..) {
        if matches!(e, Item::Sep) && tidy.last().is_none_or(|l| matches!(l, Item::Sep)) {
            continue;
        }
        tidy.push(e);
    }
    if matches!(tidy.last(), Some(Item::Sep)) {
        tidy.pop();
    }
    *entries = tidy;
}

/// The key a menu item is hidden by (Edit › Menus).
pub fn menu_key(menu: &str, label: &str) -> String {
    format!("{menu}/{label}")
}

/// Whether any shown item is in `rest`, the entries after a separator: the separator is drawn only then, so hidden
/// CJK commands leave no separator at the end of a menu (in the window and in the native macOS menu bar).
pub fn has_shown_item(app: &DesignApp, rest: &[Item]) -> bool {
    rest.iter().any(|e| match e {
        Item::Cmd { id, .. } => shown(app, id),
        Item::Sep => false,
        Item::Sub(..) => true,
    })
}

/// Shows a menu's items as framework rows: commands as `MenuItem`s with their shortcut text, check mark and enabled
/// state, submenus as submenu rows, separators as dividers. The row that ran goes in `pick`; returns how many items
/// Edit › Menus hid.
pub(super) fn menu_items(app: &DesignApp, ui: &mut egui::Ui, items: &[Item], path: &str, pick: &mut Option<Pick>) -> usize {
    use craft_ui::contract::Show as _;
    use craft_ui::display::Divider;
    use craft_ui::menu::Menu;
    let mut hidden = 0;
    for (i, it) in items.iter().enumerate() {
        match it {
            Item::Sep => {
                if has_shown_item(app, &items[i + 1..]) {
                    Divider::horizontal().show(ui);
                }
            }
            Item::Sub(name, children) => {
                let sub = format!("{path}/{name}");
                let label = row_label(crate::i18n::tr(&app.ui.language, name));
                let _ = Menu::submenu_row_enabled(ui, label, true, |ui, _| {
                    if sub == OPEN_RECENT {
                        recent_menu_items(app, ui, pick);
                    }
                    hidden += menu_items(app, ui, children, &sub, pick);
                });
            }
            Item::Cmd { id, .. } if !shown(app, id) => {}
            Item::Cmd { label, .. } if !app.ui.show_full_menus && app.ui.hidden_menu_items.contains(&menu_key(path, label)) => hidden += 1,
            Item::Cmd { label, id, params, shortcut: _ } => {
                if command_row(app, ui, label, id, params) {
                    *pick = Some(Pick::Run(id.clone(), params.clone()));
                }
            }
        }
    }
    hidden
}

/// A command's row: its label in the interface language, its shortcut in effect, its check mark, greyed when it can't
/// run. Whether it ran this pass.
fn command_row(app: &DesignApp, ui: &mut egui::Ui, label: &str, id: &str, params: &Value) -> bool {
    use craft_ui::contract::{Props as _, Show as _};
    use craft_ui::menu::MenuItem;
    let lang = &app.ui.language;
    let label = match id {
        "window.workspace" => format!("[{}]", crate::i18n::workspace_name(lang, label)),
        "window.resetWorkspace" => format!("{} {}", crate::i18n::tr(lang, "Reset"), crate::i18n::workspace_name(lang, &app.ui.workspace)),
        _ => crate::i18n::tr(lang, label).to_owned(),
    };
    let mut row = MenuItem::new(row_label(&label)).enabled(menu_enabled(app, id));
    if let Some(on) = checked(app, id, params) {
        row = row.check(on);
    }
    if let Some(sc) = shortcut_label(app, id, params) {
        row = row.shortcut(sc);
    }
    row.show(ui).ran
}

/// The File › Open Recent submenu, whose files come before its fixed items.
pub const OPEN_RECENT: &str = "File/Open Recent";

/// A recent file's menu label: its file name.
pub fn recent_label(path: &str) -> String {
    std::path::Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().to_string())
}

/// File › Open Recent's files (`app.openRecent {index}`), then a separator; nothing when empty.
pub fn recent_items(app: &DesignApp) -> Vec<Item> {
    let mut out: Vec<Item> = app
        .session
        .prefs
        .recent_files
        .iter()
        .enumerate()
        .map(|(i, path)| Item::Cmd { label: recent_label(path), id: "app.openRecent".into(), params: json!({"index": i}), shortcut: None })
        .collect();
    if !out.is_empty() {
        out.push(Item::Sep);
    }
    out
}

/// The recent files at the top of File › Open Recent: file names (not translated), the full path as tooltip. A file that
/// is gone says so in a muted line under its name (a framework row has no dimmed label of its own), and choosing it
/// says so too.
fn recent_menu_items(app: &DesignApp, ui: &mut egui::Ui, pick: &mut Option<Pick>) {
    use craft_ui::contract::{Props as _, Show as _};
    use craft_ui::display::Divider;
    use craft_ui::menu::MenuItem;
    for it in recent_items(app) {
        match it {
            Item::Cmd { label, id, params, .. } => {
                let path = params["index"].as_u64().and_then(|i| app.session.prefs.recent_files.get(i as usize)).cloned().unwrap_or_default();
                let mut row = MenuItem::new(row_label(&label));
                if !crate::chrome::recent_file_stat(ui.ctx(), &path).exists {
                    row = row.detail(crate::i18n::tr(&app.ui.language, "Missing").to_owned());
                }
                if row.tooltip(path).show(ui).ran {
                    *pick = Some(Pick::Run(id, params));
                }
            }
            Item::Sep => {
                Divider::horizontal().show(ui);
            }
            Item::Sub(..) => {}
        }
    }
}

/// Every menu item as (menu path, label), for Edit › Menus.
pub fn all_menu_items() -> Vec<(String, String)> {
    fn walk(items: &[Item], path: &str, out: &mut Vec<(String, String)>) {
        for it in items {
            match it {
                Item::Sub(name, children) => walk(children, &format!("{path}/{name}"), out),
                Item::Cmd { label, .. } => out.push((path.to_string(), label.clone())),
                Item::Sep => {}
            }
        }
    }
    let mut out = Vec::new();
    for (menu, entries) in menu_tree() {
        walk(&entries, menu, &mut out);
    }
    out
}


#[cfg(test)]
mod chotam_surface_tests {
    use super::{chotam_item_visible, chotam_panel_visible, chotam_tool_visible};

    #[test]
    fn only_book_typesetting_panels_are_exposed() {
        let visible = [
            "properties", "pages", "layers", "paragraph", "character",
            "paragraphStyles", "characterStyles", "objectStyles", "typography", "glyphs",
            "specialCharacters", "story", "storyEditor", "stroke", "swatches",
            "color", "align", "textWrap", "table", "tabs", "preflight", "effects", "library", "book",
        ];
        for panel in visible {
            assert!(chotam_panel_visible(panel), "expected {panel} to remain available");
        }

        assert!(chotam_panel_visible("tabs"), "floating Tabs panel should remain available");
        assert!(chotam_panel_visible("storyEditor"), "floating Story Editor should remain available");

        let hidden = [
            "links", "scripts", "separations", "tags", "dataMerge",
            "hyperlinks", "bookmarks", "articles", "states", "buttons", "liquid",
            "media", "transitions", "trackChanges", "notes", "conditions",
            "gradient", "pathfinder", "flexLayout", "attributes", "info",
        ];
        for panel in hidden {
            assert!(!chotam_panel_visible(panel), "expected {panel} to be removed");
        }
    }

    #[test]
    fn only_tzura_workspaces_and_book_commands_are_exposed() {
        for name in ["Book", "Typography", "Printing and Proofing"] {
            assert!(chotam_item_visible("Window", "window.workspace", &serde_json::json!({"name": name})));
        }
        for name in ["Essentials", "Advanced", "Digital Publishing", "Interactive for PDF"] {
            assert!(!chotam_item_visible("Window", "window.workspace", &serde_json::json!({"name": name})));
        }
        for id in [
            "app.menus", "app.flattener", "edit.transparencyBlendSpace", "window.newWorkspace",
            "app.exportEpub", "app.exportHtml", "app.exportPptx", "app.exportIdml",
            "app.exportInteractivePdf", "app.packageDialog", "app.qrCode",
            "object.pathfinder", "object.exportOptions", "type.pathOptions", "type.createOutlines",
            "type.fillWithPlaceholder", "changes.track", "note.new", "endnote.insert", "view.togglePresentation",
        ] {
            assert!(!chotam_item_visible("Edit", id, &serde_json::Value::Null), "expected {id} to be hidden");
        }
        for id in ["object.dropShadow", "object.innerShadow", "object.outerGlow", "object.innerGlow",
                   "object.bevel", "object.satin", "object.feather", "object.directionalFeather", "effects.dialog"] {
            assert!(chotam_item_visible("Object", id, &serde_json::Value::Null), "expected {id} to remain available");
        }
    }

    #[test]
    fn only_typesetting_tools_are_exposed() {
        for tool in [
            "selection", "directSelection", "page", "type", "rectangleFrame",
            "ellipseFrame", "polygonFrame", "rectangle", "ellipse", "polygon", "hand", "zoom",
        ] {
            assert!(chotam_tool_visible(tool), "expected {tool} to remain available");
        }
        for tool in [
            "pen", "pencil", "gradient", "eyedropper", "measure", "note",
            "contentCollector", "contentPlacer", "typeOnPath", "verticalType",
        ] {
            assert!(!chotam_tool_visible(tool), "expected {tool} to be removed");
        }
    }
}
