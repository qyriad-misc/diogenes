//! A KDE main window with standard actions and 100,000 rows from Rust: the
//! item model, the actions and the waker at work together. Its menus are what
//! KDE does with standard actions when there is no `.rc` file.

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    match linux::run() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("kde-window-with-rows: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("kde-window-with-rows shows a KDE window and runs on Linux only.");
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::error::Error;
    use std::process::ExitCode;
    use std::rc::Rc;

    use diogenes_kde_toolkit::{
        KdeActionCollectionMethods, KdeActionMethods, KdeApplication, KdeApplicationIdentity, KdeBusHandlers, KdeCellValue,
        KdeInstancePolicy, KdeItemModel, KdeItemModelSource, KdeMainWindowMethods, KdeRowId, KdeRowPlace, KdeStandardWindowOptions,
        KdeTreeViewMethods, KdeWidgetMethods, KdeXmlGuiWindowMethods, new_tree_view, new_xml_gui_window, qt,
    };

    /// A flat list whose row `n` has the id `n + 1`.
    #[derive(Debug)]
    struct Shells {
        count: usize,
    }

    impl KdeItemModelSource for Shells {
        fn row_count(&self, parent: KdeRowId) -> usize {
            if parent == KdeRowId::ROOT { self.count } else { 0 }
        }

        fn column_count(&self) -> usize {
            2
        }

        fn row_at(&self, parent: KdeRowId, row: usize) -> Option<KdeRowId> {
            (parent == KdeRowId::ROOT && row < self.count).then_some(KdeRowId(row + 1))
        }

        fn place_of(&self, row: KdeRowId) -> Option<KdeRowPlace> {
            Some(KdeRowPlace { parent: KdeRowId::ROOT, row: row.0.checked_sub(1)? })
        }

        fn cell(&self, row: KdeRowId, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            const RIGHT: i32 = (qt::QT_ALIGNMENTFLAG_ALIGNRIGHT | qt::QT_ALIGNMENTFLAG_ALIGNVCENTER) as i32;
            match (role, column) {
                (qt::QT_ITEMDATAROLE_DISPLAYROLE, 0) => KdeCellValue::Text(format!("shell {:06}", row.0)),
                (qt::QT_ITEMDATAROLE_DISPLAYROLE, _) => KdeCellValue::Text(format!("{} mm", 10 + row.0 % 90)),
                (qt::QT_ITEMDATAROLE_DECORATIONROLE, 0) => KdeCellValue::ThemeIcon("folder".to_owned()),
                (qt::QT_ITEMDATAROLE_TEXTALIGNMENTROLE, 1) => KdeCellValue::Integer(RIGHT),
                _ => KdeCellValue::Unset,
            }
        }

        fn heading(&self, column: usize, role: qt::Qt__ItemDataRole) -> KdeCellValue {
            match role {
                qt::QT_ITEMDATAROLE_DISPLAYROLE => KdeCellValue::Text(["Shell", "Size"][column].to_owned()),
                _ => KdeCellValue::Unset,
            }
        }
    }

    pub fn run() -> Result<ExitCode, Box<dyn Error>> {
        let identity = KdeApplicationIdentity {
            component_name: "kde-window-with-rows",
            translation_domain: "kde-window-with-rows",
            display_name: "Shells",
            version: "0.0.0",
            short_description: "A hundred thousand rows from Rust",
            licence: "EUPL-1.2",
            copyright: "",
            homepage: "",
            authors: &[],
            organization_domain: "example.org",
            desktop_file_name: "org.example.kde-window-with-rows",
            bug_address: "https://example.org/bugs",
        };
        let application = KdeApplication::new(identity, std::env::args_os())?;
        let ui = application.ui();
        application.register_on_bus(
            KdeInstancePolicy::Multiple,
            KdeBusHandlers { activated: Box::new(|_, _| {}), open_requested: Box::new(|_, _| {}) },
        )?;

        let window = new_xml_gui_window(ui);
        let actions = window.action_collection(ui)?;
        for standard in [qt::KSTANDARDACTION_STANDARDACTION_OPEN, qt::KSTANDARDACTION_STANDARDACTION_SELECTALL] {
            if let Some(action) = actions.add_standard_action(ui, standard)? {
                let name = action.name(ui)?;
                action.on_triggered(ui, move |_ui| println!("triggered: {name}"))?;
            }
        }
        if let Some(quit) = actions.add_standard_action(ui, qt::KSTANDARDACTION_STANDARDACTION_QUIT)? {
            quit.on_triggered(ui, KdeApplication::quit)?;
        }

        let model = KdeItemModel::new(ui, Rc::new(Shells { count: 100_000 }));
        let view = new_tree_view(ui);
        view.set_uniform_row_heights(ui, true)?;
        view.set_root_is_decorated(ui, false)?;
        view.set_selection_mode(ui, qt::QABSTRACTITEMVIEW_SELECTIONMODE_EXTENDEDSELECTION)?;
        view.set_model(ui, &model)?;
        view.set_column_width(ui, 0, 500)?;
        view.select_row(ui, &model, KdeRowId(3), false)?;
        window.set_central_widget(ui, view)?;

        window.setup_gui(ui, KdeStandardWindowOptions::DEFAULT, "kde-window-with-rowsui.rc")?;
        window.resize(ui, 800, 500)?;
        window.show(ui)?;

        let status = application.run();
        drop(model);
        Ok(status)
    }
}
