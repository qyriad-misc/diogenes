//! Which things a job did not do as asked, and why: `GnomeJobReportPlan` (0033 section 5).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use adw::prelude::*;
use diogenes_store::job::JobId;
use diogenes_store::{StoreHandle, StoreJobEnding};
use gtk::{gdk, gio, glib, pango};

use super::GnomeJobWords;
use super::ending::GnomeReportLine;
use crate::wording::{fill, name_of};

/// Shows the report of a job, over the window from which it was asked for.
///
/// It says what was so when the job ended, and that does not change. So one that is open needs nothing of the store: it stays when the job is
/// put away in another window, or forgotten.
#[derive(Debug, Clone)]
pub(crate) struct GnomeJobReports {
    words: GnomeJobWords,
    store: StoreHandle,
    /// As in the shell, not borrowed while GTK is called.
    open: Rc<RefCell<Vec<GnomeOpenReport>>>,
}

#[derive(Debug)]
struct GnomeOpenReport {
    job: JobId,
    dialog: adw::Dialog,
    /// What it is over. If that cannot be resized, as the window for jobs, libadwaita makes the dialog a window of its own.
    window: gtk::Window,
}

impl GnomeJobReports {
    pub(super) fn new(words: GnomeJobWords, store: &StoreHandle) -> Self {
        Self { words, store: store.clone(), open: Rc::default() }
    }

    pub(super) fn present(&self, job: JobId, window: &gtk::Window) {
        let already = self.open.borrow().iter().find(|open| open.job == job && open.window == *window).map(|open| open.dialog.clone());
        if let Some(dialog) = already {
            dialog.grab_focus();
            return;
        }
        let told = self.store.with(|store| {
            let view = store.view();
            let state = view.job(job)?;
            let Some(StoreJobEnding::Completed { account, .. }) = &state.ending else { return None };
            Some((name_of(&state.archive), self.words.in_the_report(*account, view.job_account(job))))
        });
        // Forgotten since the button was shown: then so is what there was to tell.
        let Some((archive, lines)) = told else { return };

        let plan = &self.words.plan.job_presentation.report;
        let title = self.words.wording.plain(&plan.title);
        let subtitle = archive.map(|archive| fill(&self.words.wording.plain(&plan.subtitle), &[("worked_on", &archive)])).unwrap_or_default();
        let (dialog, _) = dialog_of(&title, &subtitle, lines, plan.width, plan.height);

        let open = Rc::downgrade(&self.open);
        dialog.connect_closed(move |closed| {
            let Some(open) = open.upgrade() else { return };
            let gone: Vec<_> = open.borrow_mut().extract_if(.., |open| open.dialog == *closed).collect();
            drop(gone);
        });
        self.open.borrow_mut().push(GnomeOpenReport { job, dialog: dialog.clone(), window: window.clone() });
        dialog.present(Some(window));
    }

    /// `window` is about to go, and what is over it with it.
    pub(crate) fn leave(&self, window: &gtk::Window) {
        let gone: Vec<_> = self.open.borrow_mut().extract_if(.., |open| open.window == *window).collect();
        for open in gone {
            open.dialog.force_close();
        }
    }
}

/// And the list in it.
fn dialog_of(title: &str, subtitle: &str, lines: Vec<GnomeReportLine>, width: u32, height: u32) -> (adw::Dialog, gtk::ListView) {
    let header = adw::HeaderBar::builder().title_widget(&adw::WindowTitle::new(title, subtitle)).build();
    let list = list_of(lines);
    let content = adw::ToolbarView::builder().content(&gtk::ScrolledWindow::builder().hscrollbar_policy(gtk::PolicyType::Never).child(&list).build()).build();
    content.add_top_bar(&header);
    let size = |pixels: u32| i32::try_from(pixels).unwrap_or(i32::MAX);
    let dialog = adw::Dialog::builder().title(title).child(&content).content_width(size(width)).content_height(size(height)).build();
    // Else the header's close button has it, and the arrow keys do nothing.
    dialog.set_focus(Some(&list));
    // That is the list itself and none of its rows, and then no key does anything there. It has none before it is laid out.
    list.connect_map(|list| {
        let frames = Cell::new(0);
        list.add_tick_callback(move |list, _| {
            // A row has it. Or it could not be given in all this time, and nobody else is to be disturbed.
            if list.focus_child().is_some() || frames.replace(frames.get() + 1) > 60 {
                return glib::ControlFlow::Break;
            }
            list.scroll_to(0, gtk::ListScrollFlags::FOCUS, None);
            glib::ControlFlow::Continue
        });
    });
    (dialog, list)
}

/// Room at the sides of a row, and between it and the next.
const ROW_MARGIN: i32 = 12;

/// It is only read, so nothing in it can be selected. The arrow keys go through it, and Ctrl+C copies the row that has the focus.
fn list_of(lines: Vec<GnomeReportLine>) -> gtk::ListView {
    let model: gio::ListStore = lines.into_iter().map(glib::BoxedAnyObject::new).collect();
    let factory = gtk::SignalListItemFactory::new();
    factory.connect_setup(|_, item| {
        let line = |classes: &[&str]| gtk::Label::builder().xalign(0.0).wrap(true).wrap_mode(pango::WrapMode::WordChar).css_classes(classes.iter().copied().map(str::to_owned).collect::<Vec<_>>()).build();
        let row = gtk::Box::builder().orientation(gtk::Orientation::Vertical).margin_top(ROW_MARGIN / 2).margin_bottom(ROW_MARGIN / 2).margin_start(ROW_MARGIN).margin_end(ROW_MARGIN).build();
        row.append(&line(&[]));
        row.append(&line(&["dim-label"]));
        list_item(item).set_child(Some(&row));
    });
    factory.connect_bind(|_, item| {
        let item = list_item(item);
        let Some((line, [first, second])) = item.item().and_downcast::<glib::BoxedAnyObject>().zip(item.child().and_then(|row| labels_of(&row))) else { return };
        let line = line.borrow::<GnomeReportLine>();
        // Never markup, which is a label's default and is relied on: all of it may quote an archive.
        let (text, below) = match &*line {
            GnomeReportLine::Heading(text) | GnomeReportLine::NotNamed(text) => (text, None),
            GnomeReportLine::Thing { name, became } => (name, Some(became)),
        };
        first.set_label(text);
        set_class(&first, "heading", matches!(&*line, GnomeReportLine::Heading(_)));
        set_class(&first, "dim-label", matches!(&*line, GnomeReportLine::NotNamed(_)));
        second.set_visible(below.is_some());
        second.set_label(below.map_or("", String::as_str));
        item.set_accessible_label(text);
        item.set_accessible_description(below.map_or("", String::as_str));
    });
    let list = gtk::ListView::builder().model(&gtk::NoSelection::new(Some(model))).factory(&factory).build();

    let keys = gtk::ShortcutController::new();
    let copies = gtk::CallbackAction::new(|list, _| match text_with_the_focus(list) {
        Some(text) => {
            list.clipboard().set_text(&text);
            glib::Propagation::Stop
        }
        None => glib::Propagation::Proceed,
    });
    keys.add_shortcut(gtk::Shortcut::new(Some(gtk::KeyvalTrigger::new(gdk::Key::c, gdk::ModifierType::CONTROL_MASK)), Some(copies)));
    list.add_controller(keys);
    list
}

fn list_item(item: &glib::Object) -> &gtk::ListItem {
    item.downcast_ref().expect("a GtkListView gives its factory list items")
}

fn labels_of(row: &gtk::Widget) -> Option<[gtk::Label; 2]> {
    let first = row.first_child()?.downcast::<gtk::Label>().ok()?;
    let second = first.next_sibling().and_downcast()?;
    Some([first, second])
}

/// What GTK gives the focus is its own widget for a row, which has ours in it.
fn text_with_the_focus(list: &gtk::Widget) -> Option<String> {
    let focus = list.root()?.focus().filter(|focus| focus.is_ancestor(list))?;
    let labels = labels_of(&focus.first_child()?)?;
    Some(labels.iter().filter(|label| label.is_visible()).map(|label| label.label().to_string()).collect::<Vec<_>>().join("\n"))
}

fn set_class(widget: &impl IsA<gtk::Widget>, class: &str, has_it: bool) {
    if has_it {
        widget.add_css_class(class);
    } else {
        widget.remove_css_class(class);
    }
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    fn until(is_so: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            glib::MainContext::default().iteration(false);
            if is_so() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        false
    }

    /// By itself, over a window that cannot be resized, and in one that can.
    #[gtk::test]
    fn the_first_row_has_the_keyboard_when_the_report_opens() {
        adw::init().unwrap();
        for resizable in [true, false] {
            let window = adw::Window::builder().resizable(resizable).default_width(600).default_height(600).content(&gtk::Button::new()).build();
            window.present();
            until(|| window.is_mapped());
            let (dialog, list) = dialog_of("Details", "a.zip", vec![GnomeReportLine::Heading("first".to_owned()), GnomeReportLine::NotNamed("second".to_owned())], 480, 480);
            dialog.present(Some(&window));
            assert!(until(|| text_with_the_focus(list.upcast_ref()).is_some_and(|text| text == "first")), "resizable: {resizable}");
            // And keeps it.
            until(|| false);
            assert!(text_with_the_focus(list.upcast_ref()).is_some(), "resizable: {resizable}");
            dialog.force_close();
            window.destroy();
        }
    }

    /// A name is shown and not obeyed, and a row that is bound a second time has nothing left of the first.
    #[gtk::test]
    fn the_row_that_has_the_keyboard_is_what_is_copied() {
        adw::init().unwrap();
        let thing = |number: usize| GnomeReportLine::Thing { name: format!("<b>{number}</b>"), became: "It is torn.\n\nPress it again.".to_owned() };
        let lines = [GnomeReportLine::Heading("300 were left out".to_owned())].into_iter().chain((0..300).map(thing)).chain([GnomeReportLine::NotNamed("2 more".to_owned())]).collect();
        let list = list_of(lines);
        let window = gtk::Window::builder().default_width(400).default_height(300).child(&gtk::ScrolledWindow::builder().child(&list).build()).build();
        window.present();
        let text = || text_with_the_focus(list.upcast_ref());
        assert!(until(|| list.grab_focus() && text().is_some()));
        assert_eq!(text().unwrap(), "300 were left out");
        list.scroll_to(150, gtk::ListScrollFlags::FOCUS, None);
        assert!(until(|| text().is_some_and(|text| text != "300 were left out")));
        assert_eq!(text().unwrap(), "<b>149</b>\nIt is torn.\n\nPress it again.");
        list.scroll_to(301, gtk::ListScrollFlags::FOCUS, None);
        assert!(until(|| text().is_some_and(|text| text == "2 more")), "{:?}", text());
        window.destroy();
    }
}
