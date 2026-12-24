//! ENVIRONMENT SMOKE TEST, not product code.
//!
//! An `AdwApplicationWindow` with an `AdwHeaderBar` over a `GtkColumnView`
//! showing 100 000 rows from a custom `GListModel`. If this renders with
//! Adwaita styling, real fonts and symbolic icons, and shows up on the session
//! bus and in the AT-SPI tree, the GNOME half of the dev shell works.

use adw::prelude::*;
use gtk::{gio, glib};

const APP_ID: &str = "org.example.DiogenesSmokeGnome";
const ROW_COUNT: u32 = 100_000;

/// What one row of the list shows. Rows are synthesised from their index so
/// that the model never holds 100 000 objects.
#[derive(Debug, Clone, Copy)]
struct SmokeRow {
    index: u32,
}

impl SmokeRow {
    fn is_folder(&self) -> bool {
        self.index % 7 == 0
    }

    fn name(&self) -> String {
        if self.is_folder() {
            format!("folder-{:06}", self.index)
        } else {
            format!("file-{:06}.txt", self.index)
        }
    }

    fn size(&self) -> String {
        if self.is_folder() {
            "—".to_owned()
        } else {
            let bytes = u64::from(self.index) * 1_337 + 12;
            glib::format_size(bytes).to_string()
        }
    }

    fn modified(&self) -> String {
        format!("2026-{:02}-{:02}", self.index % 12 + 1, self.index % 28 + 1)
    }
}

mod rows_model {
    use super::{ROW_COUNT, SmokeRow};
    use gtk::subclass::prelude::*;
    use gtk::{gio, glib};
    use gtk::prelude::*;

    #[derive(Debug, Default)]
    pub struct SmokeRowsImp;

    #[glib::object_subclass]
    impl ObjectSubclass for SmokeRowsImp {
        const NAME: &'static str = "DiogenesSmokeRows";
        type Type = SmokeRows;
        type Interfaces = (gio::ListModel,);
    }

    impl ObjectImpl for SmokeRowsImp {}

    impl ListModelImpl for SmokeRowsImp {
        fn item_type(&self) -> glib::Type {
            glib::BoxedAnyObject::static_type()
        }

        fn n_items(&self) -> u32 {
            ROW_COUNT
        }

        fn item(&self, position: u32) -> Option<glib::Object> {
            (position < ROW_COUNT)
                .then(|| glib::BoxedAnyObject::new(SmokeRow { index: position }).upcast())
        }
    }

    glib::wrapper! {
        /// A `GListModel` that makes row objects on demand.
        pub struct SmokeRows(ObjectSubclass<SmokeRowsImp>)
            @implements gio::ListModel;
    }

    impl Default for SmokeRows {
        fn default() -> Self {
            glib::Object::new()
        }
    }
}

fn row_of(list_item: &glib::Object) -> (gtk::ListItem, SmokeRow) {
    let list_item = list_item
        .downcast_ref::<gtk::ListItem>()
        .expect("factory items of a GtkColumnView are GtkListItem")
        .clone();
    let row = *list_item
        .item()
        .and_downcast::<glib::BoxedAnyObject>()
        .expect("the model only contains BoxedAnyObject")
        .borrow::<SmokeRow>();
    (list_item, row)
}

fn name_column() -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let cell = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        cell.append(&gtk::Image::new());
        cell.append(&gtk::Label::builder().xalign(0.0).build());
        list_item.set_child(Some(&cell));
    });

    factory.connect_bind(|_, list_item| {
        let (list_item, row) = row_of(list_item);
        let cell = list_item.child().and_downcast::<gtk::Box>().unwrap();
        let icon = cell.first_child().and_downcast::<gtk::Image>().unwrap();
        let label = cell.last_child().and_downcast::<gtk::Label>().unwrap();
        icon.set_icon_name(Some(if row.is_folder() {
            "folder-symbolic"
        } else {
            "text-x-generic-symbolic"
        }));
        label.set_label(&row.name());
    });

    gtk::ColumnViewColumn::builder()
        .title("Name")
        .factory(&factory)
        .expand(true)
        .resizable(true)
        .build()
}

fn text_column(title: &str, text_of: fn(&SmokeRow) -> String) -> gtk::ColumnViewColumn {
    let factory = gtk::SignalListItemFactory::new();

    factory.connect_setup(|_, list_item| {
        let list_item = list_item.downcast_ref::<gtk::ListItem>().unwrap();
        let label = gtk::Label::builder().xalign(0.0).build();
        label.add_css_class("numeric");
        list_item.set_child(Some(&label));
    });

    factory.connect_bind(move |_, list_item| {
        let (list_item, row) = row_of(list_item);
        let label = list_item.child().and_downcast::<gtk::Label>().unwrap();
        label.set_label(&text_of(&row));
    });

    gtk::ColumnViewColumn::builder()
        .title(title)
        .factory(&factory)
        .resizable(true)
        .build()
}

fn build_window(app: &adw::Application) {
    let selection = gtk::MultiSelection::new(Some(rows_model::SmokeRows::default()));

    let column_view = gtk::ColumnView::builder()
        .model(&selection)
        .show_row_separators(false)
        .build();
    column_view.append_column(&name_column());
    column_view.append_column(&text_column("Size", SmokeRow::size));
    column_view.append_column(&text_column("Modified", SmokeRow::modified));

    let scrolled = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .child(&column_view)
        .vexpand(true)
        .build();

    let primary_menu = gio::Menu::new();
    primary_menu.append(Some("_Keyboard Shortcuts"), Some("win.show-help-overlay"));
    primary_menu.append(Some("_About Smoke Test"), Some("app.about"));

    let header = adw::HeaderBar::builder()
        .title_widget(&adw::WindowTitle::new(
            "Smoke Test",
            &format!("{ROW_COUNT} rows"),
        ))
        .build();
    header.pack_start(
        &gtk::Button::builder()
            .icon_name("document-open-symbolic")
            .tooltip_text("Open")
            .action_name("win.open")
            .build(),
    );
    header.pack_start(
        &gtk::Button::builder()
            .label("Extract")
            .action_name("win.extract")
            .css_classes(["suggested-action"])
            .build(),
    );
    header.pack_end(
        &gtk::MenuButton::builder()
            .icon_name("open-menu-symbolic")
            .tooltip_text("Main Menu")
            .menu_model(&primary_menu)
            .primary(true)
            .build(),
    );
    header.pack_end(
        &gtk::ToggleButton::builder()
            .icon_name("edit-find-symbolic")
            .tooltip_text("Search")
            .build(),
    );

    let toolbar_view = adw::ToolbarView::builder().content(&scrolled).build();
    toolbar_view.add_top_bar(&header);

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("Smoke Test")
        .default_width(760)
        .default_height(560)
        .content(&toolbar_view)
        .build();

    // Stateless actions that only report; they exist so that the session-bus
    // dump has an `org.gtk.Actions` surface to show.
    for name in ["open", "extract"] {
        let action = gio::SimpleAction::new(name, None);
        action.connect_activate(move |_, _| println!("smoke: win.{name} activated"));
        window.add_action(&action);
    }

    window.present();
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|app| {
        println!(
            "smoke: GTK {}.{}.{}, libadwaita {}.{}.{}",
            gtk::major_version(),
            gtk::minor_version(),
            gtk::micro_version(),
            adw::major_version(),
            adw::minor_version(),
            adw::micro_version(),
        );

        let about = gio::SimpleAction::new("about", None);
        about.connect_activate(|_, _| println!("smoke: app.about activated"));
        app.add_action(&about);
    });
    app.connect_activate(build_window);

    app.run()
}
