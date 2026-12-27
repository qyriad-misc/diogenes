//! Which of the plan's conditions on a window's width hold (0001 D4.2; 0010 D1.3).

use std::cell::{Cell, RefCell};
use std::fmt;
use std::rc::Rc;

use adw::prelude::*;
use diogenes_plan::gnome::GnomePlanCondition;

/// The width of one window, against every width that something in it waits for.
///
/// libadwaita has one `AdwBreakpoint` hold at a time, the last added of those that could. So nothing in a window has a breakpoint of its own:
/// there is one for each width, the widest first, and from the one that holds follows what is so of all of them.
#[derive(Clone)]
pub(crate) struct GnomeWindowWidth {
    /// The window is narrower than this, and than no other width that anything waits for. `None`: than none.
    narrower_than: Rc<Cell<Option<u32>>>,
    changed: Rc<RefCell<Vec<GnomeWidthFollower>>>,
}

type GnomeWidthFollower = Rc<dyn Fn(&GnomeWindowWidth)>;

impl GnomeWindowWidth {
    /// `conditions` are all that will ever be asked about.
    pub(crate) fn of(window: &adw::ApplicationWindow, conditions: impl IntoIterator<Item = GnomePlanCondition>) -> Self {
        let this = Self { narrower_than: Rc::default(), changed: Rc::default() };
        let mut widths: Vec<u32> = conditions.into_iter().filter_map(width_in).collect();
        widths.sort_unstable_by(|one, other| other.cmp(one));
        widths.dedup();
        for width in widths {
            // `max-width` holds at that width as well, which is not narrower than itself.
            let narrower = adw::BreakpointCondition::new_length(adw::BreakpointConditionLengthType::MaxWidth, f64::from(width) - 0.01, adw::LengthUnit::Sp);
            let breakpoint = adw::Breakpoint::new(narrower);
            let applied = this.clone();
            breakpoint.connect_apply(move |_| applied.is_now(Some(width)));
            let gone = this.clone();
            breakpoint.connect_unapply(move |_| {
                // Another may hold already.
                if gone.narrower_than.get() == Some(width) {
                    gone.is_now(None);
                }
            });
            window.add_breakpoint(breakpoint);
        }
        this
    }

    fn is_now(&self, narrower_than: Option<u32>) {
        self.narrower_than.set(narrower_than);
        let changed = self.changed.borrow().clone();
        changed.iter().for_each(|changed| changed(self));
    }

    /// As if the window were narrower than this, and than nothing else that is waited for.
    #[cfg(test)]
    pub(crate) fn pretend(&self, narrower_than: Option<u32>) {
        self.is_now(narrower_than);
    }

    pub(crate) fn holds(&self, condition: GnomePlanCondition) -> bool {
        let is_narrower_than = |sp| self.narrower_than.get().is_some_and(|width| width <= sp);
        match condition {
            GnomePlanCondition::Always => true,
            GnomePlanCondition::WindowNarrowerThan { sp } => is_narrower_than(sp),
            GnomePlanCondition::WindowAtLeast { sp } => !is_narrower_than(sp),
        }
    }

    /// Calls it now, and whenever another condition holds.
    pub(crate) fn follow(&self, changed: impl Fn(&Self) + 'static) {
        changed(self);
        self.changed.borrow_mut().push(Rc::new(changed));
    }
}

impl fmt::Debug for GnomeWindowWidth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GnomeWindowWidth").field("narrower_than", &self.narrower_than.get()).finish_non_exhaustive()
    }
}

const fn width_in(condition: GnomePlanCondition) -> Option<u32> {
    match condition {
        GnomePlanCondition::Always => None,
        GnomePlanCondition::WindowNarrowerThan { sp } | GnomePlanCondition::WindowAtLeast { sp } => Some(sp),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gtk::test]
    fn the_narrowest_width_that_holds_says_what_is_so_of_the_others() {
        const PANE: GnomePlanCondition = GnomePlanCondition::WindowAtLeast { sp: 682 };
        const SEARCH: GnomePlanCondition = GnomePlanCondition::WindowAtLeast { sp: 550 };
        const SMALL: GnomePlanCondition = GnomePlanCondition::WindowNarrowerThan { sp: 550 };

        let window = adw::ApplicationWindow::builder().build();
        let width = GnomeWindowWidth::of(&window, [SEARCH, PANE, SMALL]);
        let heard = Rc::new(Cell::new(0));
        let hears = Rc::clone(&heard);
        width.follow(move |_| hears.set(hears.get() + 1));
        let holds = || [PANE, SEARCH, SMALL, GnomePlanCondition::Always].map(|condition| width.holds(condition));

        assert_eq!(holds(), [true, true, false, true]);
        width.is_now(Some(682));
        assert_eq!(holds(), [false, true, false, true]);
        width.is_now(Some(550));
        assert_eq!(holds(), [false, false, true, true]);
        assert_eq!(heard.get(), 3);
    }
}
