// The herbarium on GNOME. See `mod.rs`.
{
    use diogenes_plan::gnome::*;

    const MENUS: &str = "https://developer.gnome.org/hig/patterns/controls/menus.html";
    const HEADER_BARS: &str = "https://developer.gnome.org/hig/patterns/containers/header-bars.html";
    const KEYBOARD: &str = "https://developer.gnome.org/hig/reference/keyboard.html";
    const DIALOGS: &str = "https://developer.gnome.org/hig/patterns/feedback/dialogs.html";
    const PLACEHOLDERS: &str = "https://developer.gnome.org/hig/patterns/feedback/placeholders.html";
    const JOBS: &str = "docs/research/gnome.md §1.3";

    helper! {
        fn app(action: HerbariumAction) -> GnomeActionName {
            GnomeActionName { group: GnomeActionGroup::App, id: action.id() }
        }
    }
    helper! {
        fn win(action: HerbariumAction) -> GnomeActionName {
            GnomeActionName { group: GnomeActionGroup::Win, id: action.id() }
        }
    }
    helper! {
        fn item(command: GnomeCommand, because: Because) -> GnomeMenuEntry {
            GnomeMenuEntry::Item(GnomeMenuItem { command, when_disabled: GnomeWhenDisabled::Insensitive, because })
        }
    }
    helper! {
        fn on_the_list(action: GnomeCatalogAction, name: &'static str, label: PlanLabel) -> GnomeCatalogActionPlan {
            GnomeCatalogActionPlan {
                action,
                group: GnomeActionGroup::Win,
                name: Cow::Borrowed(name),
                label,
                accelerators: Cow::Borrowed(&[]),
                because: rule("gnome.collection.sort-by-command", KEYBOARD),
            }
        }
    }
    helper! {
        fn keyed(title: PlanLabel, command: GnomeCommand) -> GnomeShortcutsItem {
            GnomeShortcutsItem { title, keys: GnomeShortcutKeys::OfCommand(command) }
        }
    }
    helper! {
        fn sorts(action: GnomeCatalogAction, when_disabled: GnomeWhenDisabled) -> GnomeMenuItem {
            GnomeMenuItem { command: GnomeCommand::Catalog(action), when_disabled, because: rule("gnome.collection.sort-by-command", KEYBOARD) }
        }
    }
    helper! {
        fn job(operation: HerbariumOperation, activity: &'static str, act: &'static str, go_on: Option<PlanLabel>) -> GnomeJobPlan {
            GnomeJobPlan {
                operation: operation.id(),
                activity: title(activity),
                act: title(act),
                go_on,
                with_window: list![GnomeJobSurface::JobsPopover],
                without_window: list![
                    GnomeJobSurface::Notification,
                    GnomeJobSurface::JobsWindow { shown: GnomeJobsWindowShown::WhileNotificationsDoNotPersist },
                ],
                because: rule("gnome.job.popover-else-notification-else-window", JOBS),
            }
        }
    }

    helper! {
        fn answer(answer: GnomeJobAnswer, label: PlanLabel, appearance: GnomeResponseAppearance) -> GnomeAlertResponse {
            GnomeAlertResponse { answer: GnomeAlertAnswer::AnswerJob(answer), label, appearance, is_default: false, is_close: false }
        }
    }
    helper! {
        fn has_escape(answer: GnomeJobAnswer, label: PlanLabel) -> GnomeAlertResponse {
            GnomeAlertResponse { answer: GnomeAlertAnswer::AnswerJob(answer), label, appearance: GnomeResponseAppearance::Default, is_default: false, is_close: true }
        }
    }

    GnomePlan {
        actions: list![
            GnomeActionPlan {
                name: app(HerbariumAction::Open),
                label: words("Open").with_ellipsis().with_access_key('o'),
                icon: Some(GnomeIconName(text!("document-open-symbolic"))),
                accelerators: list![GnomeAccelerator(text!("<Control>o"))],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.role-open", KEYBOARD),
            },
            GnomeActionPlan {
                name: app(HerbariumAction::OpenRecent),
                label: words("Open Recent").with_access_key('r'),
                icon: None,
                accelerators: list![],
                effect: GnomeActionEffect::OfferRecentDocuments,
                because: rule("gnome.action.role-open-recent", MENUS),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::Close),
                label: words("Close Window"),
                icon: None,
                accelerators: list![GnomeAccelerator(text!("<Control>w"))],
                effect: GnomeActionEffect::CloseWindow,
                because: rule("gnome.action.role-close", KEYBOARD),
            },
            GnomeActionPlan {
                name: app(HerbariumAction::Quit),
                label: words("Quit"),
                icon: None,
                accelerators: list![GnomeAccelerator(text!("<Control>q"))],
                effect: GnomeActionEffect::CloseEveryWindow,
                because: rule("gnome.action.role-quit", KEYBOARD),
            },
            GnomeActionPlan {
                name: app(HerbariumAction::About),
                label: words("About Herbarium").with_access_key('a'),
                icon: None,
                accelerators: list![],
                effect: GnomeActionEffect::PresentAboutDialog,
                because: rule("gnome.action.role-about", MENUS),
            },
            GnomeActionPlan {
                name: app(HerbariumAction::Preferences),
                label: words("Preferences").with_access_key('p'),
                icon: None,
                accelerators: list![GnomeAccelerator(text!("<Control>comma"))],
                effect: GnomeActionEffect::PresentPreferencesDialog,
                because: rule("gnome.action.role-preferences", KEYBOARD),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::AddSpecimens),
                label: title("add-specimens").with_ellipsis().with_access_key('d'),
                icon: Some(GnomeIconName(text!("list-add-symbolic"))),
                accelerators: list![GnomeAccelerator(text!("<Shift><Control>a"))],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.named", MENUS),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::ExportTo),
                label: title("export-to").with_ellipsis().with_access_key('x'),
                icon: None,
                accelerators: list![],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.named", MENUS),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::ExportHere),
                label: title("export-here").with_access_key('h'),
                icon: None,
                accelerators: list![],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.named", MENUS),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::ViewSpecimen),
                label: title("view-specimen").with_access_key('v'),
                icon: None,
                accelerators: list![],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.named", MENUS),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::Discard),
                label: words("Delete").with_ellipsis().with_access_key('d'),
                icon: None,
                accelerators: list![GnomeAccelerator(text!("Delete"))],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.role-delete", KEYBOARD),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::Unlock),
                label: title("unlock").with_ellipsis().with_access_key('u'),
                icon: None,
                accelerators: list![],
                effect: GnomeActionEffect::StoreOnly,
                because: rule("gnome.action.named", MENUS),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::Properties),
                label: words("Properties").with_access_key('r'),
                icon: None,
                accelerators: list![GnomeAccelerator(text!("<Alt>Return"))],
                effect: GnomeActionEffect::PresentWindow(SCENE_PROPERTIES),
                because: rule("gnome.action.role-properties", KEYBOARD),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::Find),
                label: words("Find").with_access_key('f'),
                icon: Some(GnomeIconName(text!("edit-find-symbolic"))),
                accelerators: list![GnomeAccelerator(text!("<Control>f"))],
                effect: GnomeActionEffect::RevealSearch(PART_FILTER),
                because: rule("gnome.action.role-find", KEYBOARD),
            },
            GnomeActionPlan {
                name: win(HerbariumAction::ShowDetails),
                label: title("show-details").with_access_key('s'),
                icon: None,
                accelerators: list![GnomeAccelerator(text!("F9"))],
                effect: GnomeActionEffect::StoreOnly,
                because: Because::Override {
                    supersedes: IdiomRuleId("gnome.action.named"),
                    reason: "it shows the utility pane, for which GNOME reserves F9",
                    cites: KEYBOARD,
                },
            },
        ],
        catalog_actions: list![
            GnomeCatalogActionPlan {
                action: GnomeCatalogAction::KeyboardShortcuts,
                group: GnomeActionGroup::App,
                name: text!("shortcuts"),
                label: words("Keyboard Shortcuts").with_access_key('k'),
                accelerators: list![GnomeAccelerator(text!("<Control>question"))],
                because: rule("gnome.catalog.keyboard-shortcuts", MENUS),
            },
            GnomeCatalogActionPlan {
                action: GnomeCatalogAction::CopyEntries,
                group: GnomeActionGroup::Win,
                name: text!("copy"),
                label: words("Copy").with_access_key('c'),
                accelerators: list![GnomeAccelerator(text!("<Control>c"))],
                because: rule("gnome.catalog.copy-where-dragging-out", "docs/decisions/0010-gnome-frontend.md D5.9"),
            },
            on_the_list(GnomeCatalogAction::SortBy(SPECIMENS, COLUMN_NAME), "sort-by-name", title("name")),
            on_the_list(GnomeCatalogAction::SortBy(SPECIMENS, COLUMN_SCAN_SIZE), "sort-by-scan-size", title("scan-size")),
            on_the_list(GnomeCatalogAction::SortDirection(SPECIMENS, SortDirection::Ascending), "sort-direction", words("Ascending")),
            on_the_list(GnomeCatalogAction::SortDirection(SPECIMENS, SortDirection::Descending), "sort-direction", words("Descending")),
            on_the_list(GnomeCatalogAction::ChooseColumns(SPECIMENS), "visible-columns", words("Visible Columns").with_ellipsis()),
        ],
        windows: list![
            GnomeWindowPlan {
                scene: SCENE_BROWSER,
                shape: GnomeWindowShape::ApplicationWindow,
                default_width: 900,
                default_height: 600,
                header_bar: GnomeHeaderBarPlan {
                    title: GnomeWindowTitle::DocumentElseApplication,
                    start: list![
                        GnomeHeaderItem {
                            control: GnomeHeaderControl::ActionButton(app(HerbariumAction::Open)),
                            icon: GnomeIconName(text!("document-open-symbolic")),
                            face: GnomeHeaderFace::Icon,
                            tooltip: words("Open"),
                            shown_when: GnomePlanCondition::Always,
                            when_disabled: GnomeWhenDisabled::Insensitive,
                            because: rule("gnome.header.primary-at-start", HEADER_BARS),
                        },
                        GnomeHeaderItem {
                            control: GnomeHeaderControl::ActionButton(win(HerbariumAction::AddSpecimens)),
                            icon: GnomeIconName(text!("list-add-symbolic")),
                            face: GnomeHeaderFace::Icon,
                            tooltip: title("add-specimens"),
                            shown_when: GnomePlanCondition::Always,
                            when_disabled: GnomeWhenDisabled::Hidden,
                            because: rule("gnome.header.primary-at-start", HEADER_BARS),
                        },
                    ],
                    end: list![
                        GnomeHeaderItem {
                            control: GnomeHeaderControl::PrimaryMenuButton,
                            icon: GnomeIconName(text!("open-menu-symbolic")),
                            face: GnomeHeaderFace::Icon,
                            tooltip: words("Main Menu"),
                            shown_when: GnomePlanCondition::Always,
                            when_disabled: GnomeWhenDisabled::Insensitive,
                            because: rule("gnome.header.primary-menu-at-end", MENUS),
                        },
                        GnomeHeaderItem {
                            control: GnomeHeaderControl::SearchToggle { action: win(HerbariumAction::Find), part: PART_FILTER },
                            icon: GnomeIconName(text!("edit-find-symbolic")),
                            face: GnomeHeaderFace::Icon,
                            tooltip: words("Find"),
                            shown_when: GnomePlanCondition::WindowAtLeast { sp: 450 },
                            when_disabled: GnomeWhenDisabled::Insensitive,
                            because: rule("gnome.header.if-room", HEADER_BARS),
                        },
                        GnomeHeaderItem {
                            control: GnomeHeaderControl::JobsButton,
                            icon: GnomeIconName(text!("folder-download-symbolic")),
                            face: GnomeHeaderFace::Icon,
                            tooltip: words("Show Operations"),
                            shown_when: GnomePlanCondition::Always,
                            when_disabled: GnomeWhenDisabled::Insensitive,
                            because: rule("gnome.job.popover-else-notification-else-window", JOBS),
                        },
                    ],
                    because: rule("gnome.header.document-title", HEADER_BARS),
                },
                primary_menu: Some(GnomeMenuPlan {
                    sections: list![
                        GnomeMenuSection {
                            label: None,
                            items: list![
                                item(GnomeCommand::Action(app(HerbariumAction::Open)), rule("gnome.menu.lifecycle-first", MENUS)),
                                item(GnomeCommand::Action(app(HerbariumAction::OpenRecent)), rule("gnome.menu.lifecycle-first", MENUS)),
                            ],
                        },
                        GnomeMenuSection {
                            label: None,
                            items: list![
                                item(GnomeCommand::Action(win(HerbariumAction::AddSpecimens)), rule("gnome.menu.by-group", MENUS)),
                                item(GnomeCommand::Action(win(HerbariumAction::Unlock)), rule("gnome.menu.by-group", MENUS)),
                                item(GnomeCommand::Action(win(HerbariumAction::Find)), rule("gnome.menu.by-group", MENUS)),
                                item(GnomeCommand::Action(win(HerbariumAction::Properties)), rule("gnome.menu.by-group", MENUS)),
                            ],
                        },
                        GnomeMenuSection {
                            label: None,
                            items: list![
                                GnomeMenuEntry::Submenu(GnomeSubmenuPlan {
                                    label: words("Sort"),
                                    sections: list![
                                        GnomeSubmenuSection {
                                            items: list![
                                                sorts(GnomeCatalogAction::SortBy(SPECIMENS, COLUMN_NAME), GnomeWhenDisabled::Hidden),
                                                sorts(GnomeCatalogAction::SortBy(SPECIMENS, COLUMN_SCAN_SIZE), GnomeWhenDisabled::Hidden),
                                            ],
                                        },
                                        GnomeSubmenuSection {
                                            items: list![
                                                sorts(GnomeCatalogAction::SortDirection(SPECIMENS, SortDirection::Ascending), GnomeWhenDisabled::Insensitive),
                                                sorts(GnomeCatalogAction::SortDirection(SPECIMENS, SortDirection::Descending), GnomeWhenDisabled::Insensitive),
                                            ],
                                        },
                                    ],
                                    because: rule("gnome.collection.sort-by-command", KEYBOARD),
                                }),
                                item(GnomeCommand::Catalog(GnomeCatalogAction::ChooseColumns(SPECIMENS)), rule("gnome.collection.column-chooser", KEYBOARD)),
                            ],
                        },
                        GnomeMenuSection {
                            label: None,
                            items: list![item(
                                GnomeCommand::Action(win(HerbariumAction::ShowDetails)),
                                rule("gnome.menu.by-group", MENUS)
                            )],
                        },
                        GnomeMenuSection {
                            label: None,
                            items: list![
                                item(GnomeCommand::Action(app(HerbariumAction::Preferences)), rule("gnome.menu.standard-tail", MENUS)),
                                item(GnomeCommand::Catalog(GnomeCatalogAction::KeyboardShortcuts), rule("gnome.menu.standard-tail", MENUS)),
                                item(GnomeCommand::Action(app(HerbariumAction::About)), rule("gnome.menu.standard-tail", MENUS)),
                            ],
                        },
                    ],
                    because: rule("gnome.menu.primary", MENUS),
                }),
                parts: list![
                    GnomePartPlan {
                        part: PART_SPECIMENS,
                        realised_as: GnomePartRealisation::ColumnView(GnomeColumnViewPlan {
                            sort_offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
                            chooser: Some(GnomeColumnChooserPlan {
                                title: words("Visible Columns"),
                                move_up: words("Move Up"),
                                move_down: words("Move Down"),
                                because: rule("gnome.collection.column-chooser", KEYBOARD),
                            }),
                            column_memory: Some(PlannedColumnMemory {
                                remembered_as: text!("specimen-list-columns"),
                                widths: PlannedWidthMemory::EndsWithTheWindow,
                                reset: words("Reset Columns"),
                                because: rule("gnome.collection.columns-remembered", KEYBOARD),
                            }),
                            collection: SPECIMENS,
                            shows: GnomeCollectionExtent::OneFolder,
                            columns: list![
                                GnomeColumnPlan {
                                    column: COLUMN_NAME,
                                    title: title("name"),
                                    width: GnomeColumnWidth::Expand { least_characters: 16 },
                                    shows_icon: true,
                                    initially_visible: true,
                                    because: rule("gnome.column.identifying-expands", "docs/research/gnome.md §1.4"),
                                },
                                GnomeColumnPlan {
                                    column: COLUMN_SCAN_SIZE,
                                    title: title("scan-size"),
                                    width: GnomeColumnWidth::WidestOfFormat,
                                    shows_icon: false,
                                    initially_visible: true,
                                    because: rule("gnome.column.by-value-type", "docs/research/gnome.md §1.4"),
                                },
                                GnomeColumnPlan {
                                    column: COLUMN_COLLECTED,
                                    title: title("collected"),
                                    width: GnomeColumnWidth::WidestOfFormat,
                                    shows_icon: false,
                                    initially_visible: true,
                                    because: rule("gnome.column.by-value-type", "docs/research/gnome.md §1.4"),
                                },
                                GnomeColumnPlan {
                                    column: COLUMN_KIND,
                                    title: title("kind"),
                                    width: GnomeColumnWidth::Characters(16),
                                    shows_icon: false,
                                    initially_visible: false,
                                    because: rule("gnome.column.on-request-hidden", "docs/research/gnome.md §1.4"),
                                },
                            ],
                            activation: HerbariumAction::ViewSpecimen.id(),
                            activation_gesture: GnomeActivationGesture::DoubleClick,
                            selection: GnomeSelectionIdiom::Extended,
                            tab: GnomeListTabPlan { leads: GnomeListTab::OutOfTheList, because: rule("gnome.collection.tab-leaves-the-list", "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-list-view.c") },
                            context_menu: Some(GnomeMenuPlan {
                                sections: list![
                                    GnomeMenuSection {
                                        label: None,
                                        items: list![item(
                                            GnomeCommand::Action(win(HerbariumAction::ViewSpecimen)),
                                            rule("gnome.context-menu.by-relevance", MENUS)
                                        )],
                                    },
                                    GnomeMenuSection {
                                        label: None,
                                        items: list![
                                            item(
                                                GnomeCommand::Action(win(HerbariumAction::ExportTo)),
                                                rule("gnome.context-menu.by-relevance", MENUS)
                                            ),
                                            item(
                                                GnomeCommand::Action(win(HerbariumAction::ExportHere)),
                                                rule("gnome.context-menu.by-relevance", MENUS)
                                            ),
                                            item(
                                                GnomeCommand::Catalog(GnomeCatalogAction::CopyEntries),
                                                rule("gnome.catalog.copy-where-dragging-out", "docs/decisions/0010-gnome-frontend.md D5.9")
                                            ),
                                        ],
                                    },
                                    GnomeMenuSection {
                                        label: None,
                                        items: list![item(
                                            GnomeCommand::Action(win(HerbariumAction::Discard)),
                                            rule("gnome.context-menu.destructive-last", MENUS)
                                        )],
                                    },
                                ],
                                because: rule("gnome.context-menu.selection-actions", MENUS),
                            }),
                            entry_transfer: Some(GnomeEntryTransferPlan {
                                performs: HerbariumOperation::Export.id(),
                                destination: PARAM_DESTINATION,
                                entries: PARAM_SPECIMENS,
                                drag: GnomeDragOutPolicy::MakeAfterDrop,
                                copy: GnomeCopyOutPolicy::MakeOnPaste,
                                because: rule("gnome.transfer.after-drop", "docs/decisions/0010-gnome-frontend.md D5"),
                            }),
                            empty: GnomeEmptyListPlan {
                                icon: GnomeIconName(text!("folder-symbolic")),
                                document_is_empty: PlanTold::Told(words("Herbarium is Empty")),
                                folder_is_empty: PlanTold::Told(words("Folder is Empty")),
                                not_all_was_read: PlanTold::NotTold(rule("gnome.collection.leaves-an-unread-rest-to-its-notice", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                                because: rule("gnome.collection.page-if-empty", "https://developer.gnome.org/hig/patterns/feedback/placeholders.html"),
                            },
                        }),
                        because: rule("gnome.part.collection", "docs/research/gnome.md §1.4"),
                    },
                    GnomePartPlan {
                        part: PART_LOCATION,
                        realised_as: GnomePartRealisation::PathBar { name: words("Location") },
                        because: rule("gnome.part.location", "docs/decisions/0010-gnome-frontend.md D4.2"),
                    },
                    GnomePartPlan {
                        part: PART_FILTER,
                        realised_as: GnomePartRealisation::SearchBar {
                            placeholder: words("Search Specimens"),
                            ignoring_case: true,
                            nothing_found: GnomeNothingFoundPlan {
                                icon: GnomeIconName(text!("edit-find-symbolic")),
                                title: words("No Results Found"),
                                description: platform_says("Try a different search."),
                                because: rule("gnome.filter.page-if-nothing-found", "https://developer.gnome.org/hig/patterns/feedback/placeholders.html"),
                            },
                            nothing_found_in_what_was_read: PlanTold::Told(GnomeNothingFoundPlan {
                                icon: GnomeIconName(text!("edit-find-symbolic")),
                                title: words("No Results Found"),
                                description: platform_says("Try a different search."),
                                because: rule("gnome.filter.says-so-though-not-all-was-read", "https://developer.gnome.org/hig/patterns/feedback/placeholders.html"),
                            }),
                            escape: GnomeSearchEscapePlan { from: GnomeSearchEscape::AnywhereInTheWindow, because: rule("gnome.filter.escape-ends-it", "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.1/src/nautilus-window-slot.c") },
                            found: GnomeFoundRowsPlan {
                                nearest_first: true,
                                place: GnomeFoundPlace::UnderTheName,
                                headings: GnomeFoundHeadings { near: platform_says("In “{folder}”"), elsewhere: platform_says("Elsewhere in “{document}”") },
                                because: rule("gnome.filter.whole-archive-nearest-first", "https://developer.gnome.org/hig/patterns/nav/search.html"),
                                first_find: GnomeFirstFind::IsSelectedUntilSomebodyChooses,
                                first_find_because: rule("gnome.filter.first-find-selected", "https://gitlab.gnome.org/GNOME/nautilus/-/blob/51.2/src/nautilus-files-view.c"),
                            },
                        },
                        because: rule("gnome.part.filter", "https://developer.gnome.org/hig/patterns/nav/search.html"),
                    },
                    GnomePartPlan {
                        part: PART_DETAILS,
                        realised_as: GnomePartRealisation::UtilityPane {
                            rows: list![
                                GnomeFactRowPlan { fact: FACT_CURATOR, title: title("curator"), without_its_middle_if_longer_than_a_tooltip: true },
                                GnomeFactRowPlan { fact: FACT_TOTAL_SIZE, title: title("total-size"), without_its_middle_if_longer_than_a_tooltip: true },
                                GnomeFactRowPlan { fact: FactId("specimen-count"), title: title("specimens"), without_its_middle_if_longer_than_a_tooltip: true },
                                GnomeFactRowPlan { fact: FactId("identified"), title: title("identified"), without_its_middle_if_longer_than_a_tooltip: true },
                                GnomeFactRowPlan { fact: FactId("locked"), title: title("locked"), without_its_middle_if_longer_than_a_tooltip: true },
                            ],
                            shown_at_first: false,
                            remembered_as: text!("side-pane-shown"),
                            several_selected: Some(words("{count} Items Selected")),
                            beside_content_when: GnomePlanCondition::WindowAtLeast { sp: 700 },
                        },
                        because: rule("gnome.part.detail-in-browser", "https://developer.gnome.org/hig/patterns/containers/utility-panes.html"),
                    },
                    GnomePartPlan {
                        part: PART_NOTHING_OPEN,
                        realised_as: GnomePartRealisation::StatusPage(GnomeStatusPagePlan {
                            shown_when: PlanPlaceholderCondition::NoDocument,
                            icon: GnomeIconName(text!("package-x-generic-symbolic")),
                            title: title("nothing-open"),
                            // One sentence, so GNOME's stop is left out (0015 D2.3).
                            description: Some(told("nothing-open", false)),
                            button: Some(GnomeStatusPageButton {
                                action: app(HerbariumAction::Open),
                                suggested: true,
                                because: rule("gnome.placeholder.way-out-suggested", PLACEHOLDERS),
                            }),
                        }),
                        because: rule("gnome.part.placeholder", PLACEHOLDERS),
                    },
                    GnomePartPlan {
                        part: PART_UNREADABLE,
                        realised_as: GnomePartRealisation::Unreadable(GnomeUnreadablePlan {
                            icon: GnomeIconName(text!("dialog-error-symbolic")),
                            title: title("herbarium-unreadable"),
                            button: Some(GnomeStatusPageButton {
                                action: app(HerbariumAction::Open),
                                suggested: true,
                                because: rule("gnome.placeholder.way-out-suggested", PLACEHOLDERS),
                            }),
                            way_past: None,
                            incomplete: title("herbarium-incomplete"),
                        }),
                        because: rule("gnome.part.unreadable", "https://developer.gnome.org/hig/patterns/feedback/dialogs.html"),
                    },
                    GnomePartPlan {
                        part: PART_IN_DOUBT,
                        realised_as: GnomePartRealisation::InDoubt(GnomeInDoubtPlan {
                            described_in_more_than_one_way: told("herbarium-in-doubt", false),
                            opened_though_damaged: told("herbarium-though-damaged", false),
                        }),
                        because: rule("gnome.part.in-doubt", "https://developer.gnome.org/hig/patterns/feedback/banners.html"),
                    },
                    GnomePartPlan {
                        part: PART_LOCKED,
                        realised_as: GnomePartRealisation::Banner(GnomeBannerPlan {
                            shown_when: LOCKED.id(),
                            message: told("herbarium-is-locked", false),
                            button: Some(win(HerbariumAction::Unlock)),
                        }),
                        because: rule("gnome.part.notice", "https://developer.gnome.org/hig/patterns/feedback/banners.html"),
                    },
                    GnomePartPlan {
                        part: PART_PRESSED_FLOWER,
                        realised_as: GnomePartRealisation::HandWritten,
                        because: Because::Authored { reason: "draws the selected specimen's scan" },
                    },
                ],
                housing: Some(GnomeWindowHousingPlan { housing: GnomeHousing::OneDocument, because: rule("gnome.window.one-document", "docs/decisions/0021-windows-tabs-documents.md section 2") }),
                because: rule("gnome.window.browser", "docs/research/gnome.md §1.2"),
            },
            GnomeWindowPlan {
                scene: SCENE_PROPERTIES,
                shape: GnomeWindowShape::Dialog,
                default_width: 420,
                default_height: 480,
                header_bar: GnomeHeaderBarPlan {
                    title: GnomeWindowTitle::OverTheDocument { title: words("Properties"), subtitle: words("{document}") },
                    start: list![],
                    end: list![],
                    because: rule("gnome.header.dialog", DIALOGS),
                },
                primary_menu: None,
                parts: list![GnomePartPlan {
                    part: PART_PROPERTIES,
                    realised_as: GnomePartRealisation::PropertyRows { rows: list![
                        GnomeFactRowPlan { fact: FACT_CURATOR, title: title("curator"), without_its_middle_if_longer_than_a_tooltip: true },
                        GnomeFactRowPlan { fact: FACT_TOTAL_SIZE, title: title("total-size"), without_its_middle_if_longer_than_a_tooltip: true },
                        GnomeFactRowPlan { fact: FactId("specimen-count"), title: title("specimens"), without_its_middle_if_longer_than_a_tooltip: true },
                        GnomeFactRowPlan { fact: FactId("identified"), title: title("identified"), without_its_middle_if_longer_than_a_tooltip: true },
                        GnomeFactRowPlan { fact: FactId("locked"), title: title("locked"), without_its_middle_if_longer_than_a_tooltip: true },
                    ] },
                    because: rule("gnome.part.detail-in-fact-sheet", DIALOGS),
                }],
                housing: None,
                because: rule("gnome.window.fact-sheet", DIALOGS),
            },
        ],
        empty_start: GnomeEmptyStartPlan { window: SCENE_BROWSER, because: rule("gnome.start.browser-with-placeholder", PLACEHOLDERS) },
        shortcuts_dialog: GnomeShortcutsDialogPlan {
            sections: list![
                GnomeShortcutsSection {
                    title: words("General"),
                    items: list![
                        keyed(words("Open"), GnomeCommand::Action(app(HerbariumAction::Open))),
                        keyed(words("Preferences"), GnomeCommand::Action(app(HerbariumAction::Preferences))),
                        keyed(words("Keyboard Shortcuts"), GnomeCommand::Catalog(GnomeCatalogAction::KeyboardShortcuts)),
                        keyed(words("Close"), GnomeCommand::Action(win(HerbariumAction::Close))),
                        keyed(words("Quit"), GnomeCommand::Action(app(HerbariumAction::Quit))),
                    ],
                },
                GnomeShortcutsSection {
                    title: title("herbarium"),
                    items: list![
                        keyed(title("add-specimens"), GnomeCommand::Action(win(HerbariumAction::AddSpecimens))),
                        keyed(words("Find"), GnomeCommand::Action(win(HerbariumAction::Find))),
                        keyed(words("Properties"), GnomeCommand::Action(win(HerbariumAction::Properties))),
                        keyed(title("show-details"), GnomeCommand::Action(win(HerbariumAction::ShowDetails))),
                        keyed(words("Copy"), GnomeCommand::Catalog(GnomeCatalogAction::CopyEntries)),
                        keyed(words("Delete"), GnomeCommand::Action(win(HerbariumAction::Discard))),
                    ],
                },
            ],
            because: rule("gnome.shortcuts.by-group", KEYBOARD),
        },
        gathering: list![
            GnomeGatheringPlan {
                action: HerbariumAction::Open.id(),
                steps: list![GnomeGatheringStep::FileDialog(GnomeFileDialogPlan {
                    param: PARAM_FILE,
                    mode: GnomeFileDialogMode::Open,
                    offers: GnomeFileFilter::Documents {
                        kinds: list![HERBARIUM],
                        label: words("Herbaria"),
                        all_files_label: words("All Files"),
                    },
                    title: words("Open"),
                    accept_label: words("Open").with_access_key('o'),
                })],
                because: rule("gnome.gather.files", "docs/research/gnome.md §1.2"),
            },
            GnomeGatheringPlan {
                action: HerbariumAction::AddSpecimens.id(),
                steps: list![GnomeGatheringStep::FileDialog(GnomeFileDialogPlan {
                    param: PARAM_SOURCES,
                    mode: GnomeFileDialogMode::OpenMultiple,
                    offers: GnomeFileFilter::Anything,
                    title: title("add-specimens"),
                    accept_label: words("Add").with_access_key('a'),
                })],
                because: rule("gnome.gather.files", "docs/research/gnome.md §1.2"),
            },
            GnomeGatheringPlan {
                action: HerbariumAction::ExportTo.id(),
                steps: list![GnomeGatheringStep::FileDialog(GnomeFileDialogPlan {
                    param: PARAM_DESTINATION,
                    mode: GnomeFileDialogMode::SelectFolder,
                    offers: GnomeFileFilter::Anything,
                    title: title("export-to"),
                    accept_label: words("Select").with_access_key('s'),
                })],
                because: rule("gnome.gather.files", "docs/research/gnome.md §1.2"),
            },
            GnomeGatheringPlan {
                action: HerbariumAction::Unlock.id(),
                steps: list![GnomeGatheringStep::Form(GnomeFormDialogPlan {
                    heading: title("unlock"),
                    rows: list![GnomeFormRow {
                        param: PARAM_PASSWORD,
                        label: title("password"),
                        control: GnomeFormControl::PasswordEntryRow,
                    }],
                    cancel_label: words("Cancel").with_access_key('c'),
                    accept_label: title("unlock").with_access_key('u'),
                })],
                because: rule("gnome.gather.form", DIALOGS),
            },
        ],
        consequences: list![GnomeConsequencePlan {
            action: HerbariumAction::Discard.id(),
            before: GnomeBeforeConsequence::Ask(GnomeAlertDialogPlan {
                heading: words("Delete Specimens?"),
                body: Some(PlanMessage {
                    text: PlanMessageText::Platform { text: text!("Deleted specimens cannot be recovered.") },
                    shows_final_full_stop: false,
                }),
                responses: list![
                    GnomeAlertResponse {
                        answer: GnomeAlertAnswer::Dismiss,
                        label: words("Cancel").with_access_key('c'),
                        appearance: GnomeResponseAppearance::Default,
                        is_default: true,
                        is_close: true,
                    },
                    GnomeAlertResponse {
                        answer: GnomeAlertAnswer::Proceed,
                        label: words("Delete").with_access_key('d'),
                        appearance: GnomeResponseAppearance::Destructive,
                        is_default: false,
                        is_close: false,
                    },
                ],
            }),
            because: rule("gnome.consequence.ask-if-irreversible", DIALOGS),
        }],
        questions: list![GnomeQuestionPlan {
            question: HerbariumQuestion::UnknownSpecies.id(),
            dialog: GnomeAlertDialogPlan {
                heading: title("keep-unknown-species"),
                // Two sentences, so the stop stays.
                body: Some(told("unknown-species", true)),
                responses: list![
                    GnomeAlertResponse {
                        answer: GnomeAlertAnswer::Choose(HerbariumChoice::CancelAdding.id()),
                        label: title("cancel-adding").with_access_key('c'),
                        appearance: GnomeResponseAppearance::Default,
                        is_default: false,
                        is_close: true,
                    },
                    GnomeAlertResponse {
                        answer: GnomeAlertAnswer::Choose(HerbariumChoice::DropSpecimens.id()),
                        label: title("drop-specimens").with_access_key('d'),
                        appearance: GnomeResponseAppearance::Destructive,
                        is_default: false,
                        is_close: false,
                    },
                    GnomeAlertResponse {
                        answer: GnomeAlertAnswer::Choose(HerbariumChoice::KeepAsUnknown.id()),
                        label: title("keep-as-unknown").with_access_key('k'),
                        appearance: GnomeResponseAppearance::Suggested,
                        is_default: true,
                        is_close: false,
                    },
                ],
            },
            because: rule("gnome.question.button-roles", DIALOGS),
        }],
        jobs: list![
            job(HerbariumOperation::Open, "opening", "open", None),
            job(HerbariumOperation::AddSpecimens, "updating", "update", Some(title("add-anyway").with_access_key('a'))),
            job(HerbariumOperation::Export, "exporting", "export", Some(title("export-anyway").with_access_key('e'))),
            job(HerbariumOperation::Discard, "discarding", "discard", None),
        ],
        job_presentation: GnomeJobPresentationPlan {
            one: words("{activity} “{worked_on}”"),
            several: words("{count} Operations in Progress"),
            waiting: words("Waiting for an answer"),
            ended: GnomeJobEndingWords {
                completed: words("Finished {activity} “{worked_on}”"),
                left_out_one: platform_says("One specimen was left out."),
                left_out_many: platform_says("{count} specimens were left out."),
                left_incomplete_one: platform_says("One unfinished file could not be removed."),
                left_incomplete_many: platform_says("{count} unfinished files could not be removed."),
                called_otherwise_one: platform_says("One specimen has another name here."),
                called_otherwise_many: platform_says("{count} specimens have another name here."),
                kept_as_chosen_one: platform_says("One specimen was kept, as you chose."),
                kept_as_chosen_many: platform_says("{count} specimens were kept, as you chose."),
                in_place_one: platform_says("One specimen was finished before this stopped, and was not removed."),
                in_place_many: platform_says("{count} specimens were finished before this stopped, and were not removed."),
                in_place_some: platform_says("Some specimens were finished before this stopped, and were not removed."),
                in_place_perhaps: platform_says("Some specimens may have been finished before this stopped."),
                cancelled: words("Cancelled {activity} “{worked_on}”"),
                failed: words("Failed to {act} “{worked_on}”"),
            },
            row: GnomeJobRowPlan {
                line: PlanJobLineOrder { steps: list![
                    step(JobCircumstance::CleaningUp, PlanJobLineAnswer::Told, rule("gnome.job.says-first-that-it-cleans-up", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::ToldToStop, PlanJobLineAnswer::Told, rule("gnome.job.says-that-it-was-told-to-stop", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::AsksSomething, PlanJobLineAnswer::Told, rule("gnome.job.says-that-it-waits-for-an-answer", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::Queued, PlanJobLineAnswer::Told, rule("gnome.job.says-why-it-has-not-begun", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::MakesFolders, PlanJobLineAnswer::Told, rule("gnome.job.counts-folders-while-making-them", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::HasAmounts, PlanJobLineAnswer::Told, rule("gnome.job.says-how-much-is-done", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::StandsStill, PlanJobLineAnswer::PassedOver, rule("gnome.job.keeps-its-amounts-while-paused", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::Stalled, PlanJobLineAnswer::PassedOver, rule("gnome.job.does-not-say-that-it-is-stalled", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                ] },
                queued: GnomeJobQueuedWords {
                    at_once: words("Waiting for other tasks"),
                    same_device: words("Waiting for another task on the same disk"),
                    unfinished: words("Waiting for tasks that are paused or need attention"),
                },
                of_a_known_total: words("{done} of {total}"),
                of_an_unknown_total: words("{done}"),
                making_folders: words("Making folders: {done} of {total}"),
                making_folders_of_an_unknown_total: words("Making folders: {done}"),
                cancelling: words("Cancelling…"),
                cleaning_up: words("Cleaning up…"),
                cancel_icon: GnomeIconName(text!("process-stop-symbolic")),
                cancel: words("Cancel"),
                answer: words("Answer").with_ellipsis(),
                details: words("Details"),
                close_icon: GnomeIconName(text!("window-close-symbolic")),
                close: words("Close"),
                because: rule("gnome.job.row", JOBS),
            },
            toast: GnomeJobToastPlan {
                completed: words("{activity} “{worked_on}” has finished"),
                open_folder: words("Open Folder"),
                folder_not_shown: platform_says("“{folder}” could not be opened."),
                because: rule("gnome.job.toast-when-it-ends", "https://developer.gnome.org/hig/patterns/feedback/toasts.html"),
            },
            not_done: GnomeJobNotDonePlan { unanswerable_for_ms: 1000, because: rule("gnome.job.not-done-is-an-alert", "docs/decisions/0058-a-failed-job-in-the-window-in-front.md") },
            report: GnomeJobReportPlan {
                title: words("Details"),
                subtitle: words("{worked_on}"),
                width: 480,
                height: 480,
                now_called: platform_says("It is now “{name}”."),
                not_named_one: platform_says("One more is not named here."),
                not_named_many: platform_says("{count} more are not named here."),
                because: rule("gnome.job.report-in-a-dialog", "docs/decisions/0033-finished-with-remarks.md section 5"),
            },
            leftover: GnomeLeftoverRowPlan {
                heading: words("Unfinished Files Left Behind"),
                will_try_again: platform_says("The app will try again when it next starts."),
                folder_not_there: platform_says("Look for the disk that these folders are on."),
                given_up: platform_says("Remove what is in these folders yourself."),
                open_folder: words("Open Folder"),
                because: rule("gnome.job.leftovers-among-the-jobs", "docs/decisions/0033-finished-with-remarks.md section 6"),
            },
            notification: GnomeJobNotificationPlan {
                waiting_line: words("{job}: waiting for an answer"),
                button: words("Show Details"),
                invokes: GnomeCatalogAction::ShowOperations,
                because: rule("gnome.job.notification", JOBS),
            },
            window: GnomeJobsWindowPlan {
                title: words("Operations"),
                width: 400,
                because: rule("gnome.job.window-without-close-button", JOBS),
            },
            inhibit: GnomeJobInhibitPlan {
                flags: list![GnomeInhibitFlag::Logout, GnomeInhibitFlag::Suspend],
                because: rule("gnome.job.holds-up-logout", JOBS),
            },
            because: rule("gnome.job.says-what-and-of-what", JOBS),
        },
        job_questions: GnomeJobQuestionsPlan {
            name_taken: GnomeNameTakenPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: words("Replace “{name}”?"),
                    body: Some(platform_says("Something with this name is already in “{destination}”.")),
                    responses: list![
                        has_escape(GnomeJobAnswer::StopJob, words("Cancel")),
                        answer(GnomeJobAnswer::Skip, words("Skip"), GnomeResponseAppearance::Default),
                        answer(GnomeJobAnswer::Replace, words("Replace"), GnomeResponseAppearance::Destructive),
                    ],
                },
                about: words("{activity} “{worked_on}”"),
                left: GnomeJobQuestionLeft::PressesItsButton,
                focus: GnomeJobAnswer::Skip,
                unanswerable_for_ms: 1000,
                existing: words("Already There"),
                incoming: words("New"),
                size: words("Size: {size}"),
                modified: words("Last modified: {modified}"),
                keep_both: GnomeKeepBothPlan {
                    expander: words("Keep Both"),
                    name: words("New name"),
                    placeholder: words("Chosen automatically"),
                    response: words("Keep Both"),
                },
                for_all: words("Apply to everything whose name is taken"),
                because: rule("gnome.job.asks-before-replacing", DIALOGS),
            },
            name_taken_by_a_folder: GnomeNameTakenByAFolderPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: words("“{name}” Is a Folder"),
                    body: Some(platform_says("A folder with this name is already in “{destination}”. It stays as it is.")),
                    responses: list![
                        has_escape(GnomeJobAnswer::StopJob, words("Cancel")),
                        answer(GnomeJobAnswer::Skip, words("Skip"), GnomeResponseAppearance::Default),
                        answer(GnomeJobAnswer::KeepBoth, words("Keep Both"), GnomeResponseAppearance::Default),
                    ],
                },
                expander: words("Choose a Name"),
                because: rule("gnome.job.never-replaces-a-folder", DIALOGS),
            },
            password: GnomeJobPasswordPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: words("Password Required"),
                    body: Some(platform_says("“{locked}” is password-protected.")),
                    responses: list![
                        has_escape(GnomeJobAnswer::KeepLocked, words("Keep Locked")),
                        answer(GnomeJobAnswer::Unlock, words("Unlock"), GnomeResponseAppearance::Suggested),
                    ],
                },
                left: GnomeJobQuestionLeft::PressesItsButton,
                body_after_a_wrong_one: platform_says("That password does not open “{locked}”."),
                entry: words("Password"),
                because: rule("gnome.job.asks-for-password", DIALOGS),
            },
            entry_failed: GnomeEntryFailedPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: words("Problem With “{item}”"),
                    body: None,
                    responses: list![
                        answer(GnomeJobAnswer::StopJob, words("Stop"), GnomeResponseAppearance::Default),
                        answer(GnomeJobAnswer::Skip, words("Skip"), GnomeResponseAppearance::Default),
                        answer(GnomeJobAnswer::TryAgain, words("Try Again"), GnomeResponseAppearance::Default),
                    ],
                },
                left: GnomeJobQuestionLeft::SetsAside,
                for_all: words("Apply to every later problem"),
                because: rule("gnome.job.asks-after-a-failure", DIALOGS),
            },
            go_ahead: GnomeGoAheadPlan {
                dialog: GnomeAlertDialogPlan {
                    heading: words("Make {folders} Folders?"),
                    body: Some(platform_says("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    responses: list![
                        has_escape(GnomeJobAnswer::StopJob, words("Cancel")),
                        answer(GnomeJobAnswer::GoAhead, words("{go_on}"), GnomeResponseAppearance::Default),
                    ],
                },
                about: words("{activity} “{worked_on}”"),
                body_of_one: platform_says("One item from “{worked_on}” makes {folders} folders that it does not list."),
                left: GnomeJobQuestionLeft::PressesItsButton,
                so_far: GnomeGoAheadWords { heading: words("Make More Than {folders} Folders?"), body: platform_says("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."), body_of_one: Some(platform_says("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list.")) },
                lacks_bytes: GnomeGoAheadWords { heading: words("Not Enough Space"), body: platform_says("This takes {needed}, and “{destination}” has {free} free."), body_of_one: None },
                lacks_files: GnomeGoAheadWords { heading: words("Too Many Files for the Disk"), body: platform_says("This makes {needed} files and folders, and “{destination}” has room for {free} more."), body_of_one: Some(platform_says("This makes one file or folder, and “{destination}” has room for {free} more.")) },
                because: rule("gnome.job.asks-before-too-much", "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4"),
            },
            window_asked_to_close: GnomeWindowAskedToClosePlan {
                does: GnomeWindowAskedToClose::StaysWithItsQuestion,
                because: rule("gnome.job.question-keeps-its-window", "docs/decisions/0049-gnome-window-closed-under-a-question.md"),
            },
        },
        quit_with_jobs: None,
        refusals: GnomeRefusalsPlan {
            one: words("Failed to {act} “{worked_on}”"),
            same_operation: words("Failed to {act}"),
            settings_not_saved: words("Settings Not Saved"),
            setting_not_written: PlanMessage { text: PlanMessageText::Platform { text: text!("the disk may be full.") }, shows_final_full_stop: false },
            no_storage: GnomeNoStorageWords {
                app_is_incomplete: platform_says("half of this app is missing."),
                not_begun: platform_says("it did not begin."),
                folder_is_closed: platform_says("“{folder}” is closed."),
            },
            other: words("Action Not Performed"),
            line: words("“{name}”: {message}"),
            lines: 3,
            more: platform_says("And {count} more."),
            mistake: platform_says("That is a mistake in this app. Its log says more."),
            not_in_a_folder: platform_says("It is in no folder. Copy it to one first."),
            no_such_destination: platform_says("“{folder}” is no folder. Choose another one."),
            close: words("Close"),
            because: rule("gnome.refusal.alert", "docs/decisions/0030-refusals-nobody-waits-for.md item 4"),
        },
        setting_defaults: list![
            SettingDefaultPlan { setting: SETTING_RESOLUTION.id(), value: ParamConstant::Number(300), because: rule("gnome.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_WITH_NOTES.id(), value: ParamConstant::Flag(false), because: rule("gnome.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CONTENT, value: ParamConstant::Choice(HerbariumChoice::Scans.id()), because: rule("gnome.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_FOLDER, value: ParamConstant::NoDirectoryChosen, because: rule("gnome.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CAPTION, value: ParamConstant::Text(""), because: rule("gnome.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_TRUSTED_SOURCES, value: ParamConstant::Text(""), because: rule("gnome.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
        ],
        settings: Some(GnomeSettingsPlan {
            taken: GnomeSettingsTaken::AtOnce,
            searchable: false,
            pages: list![GnomeSettingsPagePlan {
                page: PAGE_EXPORT,
                title: title("exporting"),
                icon: GnomeIconName(text!("folder-download-symbolic")),
                groups: list![
                    GnomeSettingsGroupPlan {
                        title: Some(title("scans")),
                        description: None,
                        rows: list![
                            GnomeSettingRowPlan {
                                setting: SETTING_RESOLUTION.id(),
                                control: GnomeSettingControl::SpinRow,
                                title: title("resolution"),
                                subtitle: Some(told("resolution", false)),
                                because: rule("gnome.settings.row-by-type", "https://developer.gnome.org/hig/patterns/containers/boxed-lists.html"),
                            },
                            GnomeSettingRowPlan {
                                setting: SETTING_WITH_NOTES.id(),
                                control: GnomeSettingControl::SwitchRow,
                                title: title("with-notes"),
                                subtitle: None,
                                because: rule("gnome.settings.row-by-type", "https://developer.gnome.org/hig/patterns/containers/boxed-lists.html"),
                            },
                        ],
                    },
                    GnomeSettingsGroupPlan {
                        title: None,
                        description: Some(platform_says("Which of them to keep.")),
                        rows: list![
                            GnomeSettingRowPlan {
                                setting: SETTING_CONTENT,
                                control: GnomeSettingControl::ComboRow {
                                    choices: list![
                                        GnomeSettingChoicePlan { choice: HerbariumChoice::Scans.id(), label: title("scans") },
                                        GnomeSettingChoicePlan { choice: HerbariumChoice::LabelsOnly.id(), label: title("labels-only") },
                                    ],
                                },
                                title: title("content"),
                                subtitle: None,
                                because: rule("gnome.settings.row-by-type", "https://developer.gnome.org/hig/patterns/containers/boxed-lists.html"),
                            },
                            GnomeSettingRowPlan {
                                setting: SETTING_FOLDER,
                                control: GnomeSettingControl::FolderRow { choose: words("Choose Folder"), none: words("None") },
                                title: title("destination"),
                                subtitle: None,
                                because: rule("gnome.settings.row-by-type", "https://developer.gnome.org/hig/patterns/containers/boxed-lists.html"),
                            },
                            GnomeSettingRowPlan {
                                setting: SETTING_CAPTION,
                                control: GnomeSettingControl::EntryRow,
                                title: title("label"),
                                subtitle: None,
                                because: rule("gnome.settings.row-by-type", "https://developer.gnome.org/hig/patterns/containers/boxed-lists.html"),
                            },
                        ],
                    },
                ],
            }],
            locked: platform_says("The administrator of this computer has set this."),
            no_storage: platform_says("Settings cannot be changed, because a part of this app is not installed."),
            because: rule("gnome.settings.preferences-dialog", "https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.PreferencesDialog.html"),
        }),
        row_in_doubt: GnomeRowInDoubtPlan {
            icon: GnomeIconName(text!("dialog-warning-symbolic")),
            place: GnomeRowMarkPlace::AfterName,
            description: platform_says("This item is described in two ways."),
            because: rule("gnome.collection.mark-if-in-doubt", "docs/decisions/0050-gnome-mark-on-a-doubtful-row.md"),
        },
        spelled_name: GnomeSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: rule("gnome.collection.spells-out-what-is-hidden", "docs/decisions/0071-a-name-that-cannot-be-seen.md"),
        },
        name_order: GnomeNameOrderPlan { order: GnomeNameOrder::AsInFiles, because: rule("gnome.collection.order-of-names", "docs/decisions/0048-defaults-and-the-platform.md section 5") },
        automation: GnomeAutomationPlan {
            interface: text!("org.example.Herbarium1"),
            object_path: text!("/org/example/Herbarium"),
            methods: list![
                GnomeDbusMethod { operation: HerbariumOperation::Open.id(), member: text!("Open") },
                GnomeDbusMethod { operation: HerbariumOperation::AddSpecimens.id(), member: text!("AddSpecimens") },
                GnomeDbusMethod { operation: HerbariumOperation::Export.id(), member: text!("Export") },
                GnomeDbusMethod { operation: HerbariumOperation::Discard.id(), member: text!("Discard") },
                GnomeDbusMethod { operation: HerbariumOperation::Unlock.id(), member: text!("Unlock") },
            ],
            because: rule("gnome.automation.dbus-names", "https://dbus.freedesktop.org/doc/dbus-api-design.html"),
        },
    }
}
