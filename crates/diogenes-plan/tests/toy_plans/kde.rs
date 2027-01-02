// The herbarium on KDE Plasma. See `mod.rs`.
{
    use diogenes_plan::kde::*;

    const STANDARDS: &str = "https://invent.kde.org/frameworks/kxmlgui/-/blob/master/src/ui_standards.rc";
    const STANDARD_ACTIONS: &str = "https://invent.kde.org/frameworks/kconfig/-/blob/master/src/gui/kstandardactions_p.h";
    const ARK_PART: &str = "https://invent.kde.org/utilities/ark/-/blob/master/part/ark_part.rc";
    const ARK_WINDOW: &str = "https://invent.kde.org/utilities/ark/-/blob/master/app/mainwindow.cpp";
    const IDIOMS: &str = "docs/research/kde.md §1.1";
    const FREE_ACTIONS: &str = "https://invent.kde.org/frameworks/kxmlgui/-/blob/master/src/kxmlguiwindow.cpp";

    helper! {
        fn standard(action: HerbariumAction, name: &'static str, is: KdeStandardAction, effect: KdeActionEffect) -> KdeActionPlan {
            KdeActionPlan {
                action: action.id(),
                name: KdeActionName(text!(name)),
                made_by: KdeActionMaker::KStandardAction(is),
                effect,
                description: None,
                because: rule("kde.action.standard", STANDARD_ACTIONS),
            }
        }
    }
    helper! {
        fn custom(action: HerbariumAction, label: PlanLabel, icon: &'static str) -> KdeActionPlan {
            KdeActionPlan {
                action: action.id(),
                name: KdeActionName(text!(action.id().0)),
                made_by: KdeActionMaker::Custom(KdeCustomAction {
                    label,
                    icon: Some(KdeIconName(text!(icon))),
                    default_shortcuts: list![],
                    without_a_selection: None,
                    tool_bar_menu: None,
                }),
                effect: KdeActionEffect::StoreOnly,
                description: None,
                because: rule("kde.action.named", IDIOMS),
            }
        }
    }
    helper! {
        fn free(name: &'static str, made_by: KdeCatalogActionMaker) -> KdeCatalogActionPlan {
            KdeCatalogActionPlan { name: KdeActionName(text!(name)), made_by, effect: KdeActionEffect::FrameworkHandles, category: None, because: rule("kde.catalog.frameworks", FREE_ACTIONS) }
        }
    }
    helper! {
        fn sorts(name: &'static str, label: PlanLabel, effect: KdeActionEffect) -> KdeCatalogActionPlan {
            KdeCatalogActionPlan {
                name: KdeActionName(text!(name)),
                made_by: KdeCatalogActionMaker::Custom(KdeCatalogCustomAction { label, icon: None, keys_of: None, default_shortcuts: list![] }),
                effect,
                category: Some(words("Sorting")),
                because: rule("kde.collection.sort-by-command", IDIOMS),
            }
        }
    }
    // An entry of a menu that `ui_standards.rc` makes for us.
    helper! {
        fn by_the_standards(name: &'static str) -> KdeMenuEntry {
            KdeMenuEntry {
                item: KdeMenuItem::Action(KdeActionName(text!(name))),
                placed_by: KdeRcFile::Standards,
                because: rule("kde.menu.standard-place", STANDARDS),
            }
        }
    }
    helper! {
        fn ours(name: &'static str) -> KdeMenuEntry {
            KdeMenuEntry {
                item: KdeMenuItem::Action(KdeActionName(text!(name))),
                placed_by: KdeRcFile::Ours,
                because: rule("kde.menu.by-group", ARK_PART),
            }
        }
    }
    helper! {
        fn line() -> KdeMenuEntry {
            KdeMenuEntry { item: KdeMenuItem::Separator, placed_by: KdeRcFile::Ours, because: rule("kde.menu.by-group", ARK_PART) }
        }
    }
    helper! {
        fn on_tool_bar(item: KdeToolBarItem, placed_by: KdeRcFile, because: Because) -> KdeToolBarEntry {
            KdeToolBarEntry { item, placed_by, shown_when: KdePlanCondition::Always, because }
        }
    }
    helper! {
        fn button(name: &'static str) -> KdeToolBarItem {
            KdeToolBarItem::Action { name: KdeActionName(text!(name)), priority: KdeToolBarPriority::Normal }
        }
    }
    helper! {
        fn column(column: ColumnId, key: &'static str, width: KdeColumnWidth, shows_icon: bool, initially_visible: bool) -> KdeColumnPlan {
            KdeColumnPlan {
                column,
                title: title(key),
                width,
                shows_icon,
                initially_visible,
                sort_words: Some(KdeSortWords { ascending: words("A-Z"), descending: words("Z-A") }),
                because: rule("kde.column.by-value-type", ARK_PART),
            }
        }
    }
    helper! {
        fn job(operation: HerbariumOperation, activity: &'static str, act: &'static str, go_on: Option<PlanLabel>) -> KdeJobPlan {
            KdeJobPlan {
                operation: operation.id(),
                activity: title(activity),
                act: title(act),
                go_on,
                about_label: title("herbarium"),
                destination_label: words("Destination"),
                with_window: list![KdeJobSurface::KioJobTracker, KdeJobSurface::WindowJobTracker],
                without_window: list![KdeJobSurface::KioJobTracker],
                reports_progress_immediately: false,
                because: rule("kde.job.kio-tracker", IDIOMS),
            }
        }
    }

    KdePlan {
        actions: list![
            standard(HerbariumAction::Open, "file_open", KdeStandardAction::Open, KdeActionEffect::StoreOnly),
            standard(HerbariumAction::OpenRecent, "file_open_recent", KdeStandardAction::OpenRecent, KdeActionEffect::OfferRecentDocuments),
            standard(HerbariumAction::Close, "file_close", KdeStandardAction::Close, KdeActionEffect::CloseWindow),
            standard(HerbariumAction::Quit, "file_quit", KdeStandardAction::Quit, KdeActionEffect::CloseWindow),
            KdeActionPlan {
                action: HerbariumAction::About.id(),
                name: KdeActionName(text!("help_about_app")),
                made_by: KdeActionMaker::HelpMenu,
                effect: KdeActionEffect::FrameworkHandles,
                description: None,
                because: rule("kde.action.about-from-help-menu", FREE_ACTIONS),
            },
            standard(HerbariumAction::Preferences, "options_configure", KdeStandardAction::Preferences, KdeActionEffect::ShowConfigDialog),
            KdeActionPlan {
                action: HerbariumAction::AddSpecimens.id(),
                name: KdeActionName(text!("add-specimens")),
                made_by: KdeActionMaker::Custom(KdeCustomAction {
                    label: title("add-specimens").with_ellipsis().with_access_key('a'),
                    icon: Some(KdeIconName(text!("list-add"))),
                    default_shortcuts: list![KdeKeySequence(text!("Ctrl+Shift+A"))],
                    without_a_selection: None,
                    tool_bar_menu: Some(KdeToolBarMenuPlan {
                        actions: list![KdeActionName(text!("unlock"))],
                        because: rule("kde.toolbar.one-icon-once", ARK_PART),
                    }),
                }),
                effect: KdeActionEffect::StoreOnly,
                description: None,
                because: rule("kde.action.named", IDIOMS),
            },
            custom(HerbariumAction::ExportTo, title("export-to").with_ellipsis().with_access_key('x'), "document-export"),
            custom(HerbariumAction::ExportHere, title("export-here"), "document-export"),
            custom(HerbariumAction::ViewSpecimen, title("view-specimen"), "document-preview"),
            standard(HerbariumAction::Discard, "deletefile", KdeStandardAction::DeleteFile, KdeActionEffect::StoreOnly),
            custom(HerbariumAction::Unlock, title("unlock").with_ellipsis(), "object-unlocked"),
            KdeActionPlan {
                action: HerbariumAction::Properties.id(),
                name: KdeActionName(text!("properties")),
                made_by: KdeActionMaker::Custom(KdeCustomAction {
                    label: words("Properties"),
                    icon: Some(KdeIconName(text!("document-properties"))),
                    default_shortcuts: list![KdeKeySequence(text!("Alt+Return"))],
                    without_a_selection: None,
                    tool_bar_menu: None,
                }),
                effect: KdeActionEffect::ShowWindow(SCENE_PROPERTIES),
                description: None,
                because: rule("kde.action.role-properties", "https://invent.kde.org/utilities/ark/-/blob/master/part/part.cpp"),
            },
            standard(HerbariumAction::Find, "edit_find", KdeStandardAction::Find, KdeActionEffect::ShowFilterBar(PART_FILTER)),
            KdeActionPlan {
                action: HerbariumAction::ShowDetails.id(),
                name: KdeActionName(text!("show-details")),
                made_by: KdeActionMaker::Custom(KdeCustomAction {
                    label: title("show-details"),
                    icon: Some(KdeIconName(text!("view-sidetree"))),
                    default_shortcuts: list![],
                    without_a_selection: None,
                    tool_bar_menu: None,
                }),
                effect: KdeActionEffect::StoreOnly,
                description: None,
                because: rule("kde.action.named", IDIOMS),
            },
        ],
        catalog_actions: list![
            KdeCatalogActionPlan {
                name: KdeActionName(text!("sort")),
                made_by: KdeCatalogActionMaker::ActionMenu {
                    label: words("Sort By"),
                    icon: Some(KdeIconName(text!("view-sort"))),
                    items: list![KdeMenuItem::Action(KdeActionName(text!("sort_by_name"))), KdeMenuItem::Separator, KdeMenuItem::Action(KdeActionName(text!("ascending")))],
                    button: KdeMenuButton::OpensOnAClick,
                },
                effect: KdeActionEffect::FrameworkHandles,
                category: None,
                because: rule("kde.collection.sort-by-command", IDIOMS),
            },
            sorts("sort_by_name", title("name"), KdeActionEffect::SortBy(SPECIMENS, COLUMN_NAME)),
            sorts("ascending", words("Ascending"), KdeActionEffect::SortDirection(SPECIMENS, SortDirection::Ascending)),
            free("options_show_menubar", KdeCatalogActionMaker::KStandardAction(KdeStandardAction::ShowMenubar)),
            free("hamburger_menu", KdeCatalogActionMaker::KStandardAction(KdeStandardAction::HamburgerMenu)),
            free("options_configure_keybinding", KdeCatalogActionMaker::SetupGuiKeys),
            free("options_configure_toolbars", KdeCatalogActionMaker::SetupGuiToolBar),
            free("open_kcommand_bar", KdeCatalogActionMaker::MainWindow),
            free("help_contents", KdeCatalogActionMaker::HelpMenu),
            free("help_whats_this", KdeCatalogActionMaker::HelpMenu),
            free("help_report_bug", KdeCatalogActionMaker::HelpMenu),
            free("switch_application_language", KdeCatalogActionMaker::HelpMenu),
            free("help_about_kde", KdeCatalogActionMaker::HelpMenu),
        ],
        windows: list![
            KdeWindowPlan {
                scene: SCENE_BROWSER,
                frame: KdeWindowFrame::XmlGuiWindow(KdeXmlGuiPlan {
                    xml_file: text!("herbariumui.rc"),
                    setup_gui: KdeSetupGuiOptions { tool_bar: true, keys: true, status_bar: false, save: true, create: true },
                    menu_bar_initially_visible: false,
                    hamburger_menu: KdeHamburgerMenuPlan {
                        items: list![
                            KdeHamburgerMenuItem::Action(KdeActionName(text!("add-specimens"))),
                            KdeHamburgerMenuItem::Separator,
                            KdeHamburgerMenuItem::MenuOfMenuBar(text!("herbarium")),
                            KdeHamburgerMenuItem::MenuOfMenuBar(text!("settings")),
                        ],
                        because: rule("kde.hamburger.what-matters", "https://develop.kde.org/hig/layout_and_nav/#menus"),
                    },
                    menu_bar: list![
                        KdeMenuPlan {
                            name: text!("file"),
                            title: None,
                            entries: list![
                                by_the_standards("file_open"),
                                by_the_standards("file_open_recent"),
                                by_the_standards("file_close"),
                                by_the_standards("file_quit"),
                            ],
                            because: rule("kde.menu.standard-place", STANDARDS),
                        },
                        KdeMenuPlan {
                            name: text!("edit"),
                            title: None,
                            entries: list![by_the_standards("edit_find")],
                            because: rule("kde.menu.standard-place", STANDARDS),
                        },
                        KdeMenuPlan {
                            name: text!("herbarium"),
                            title: Some(title("herbarium").with_access_key('h')),
                            entries: list![
                                ours("add-specimens"),
                                ours("unlock"),
                                line(),
                                KdeMenuEntry {
                                    item: KdeMenuItem::Submenu(KdeMenuPlan {
                                        name: text!("specimen"),
                                        title: Some(title("specimen").with_access_key('s')),
                                        entries: list![
                                            ours("view-specimen"),
                                            ours("export-to"),
                                            ours("export-here"),
                                            line(),
                                            ours("deletefile"),
                                        ],
                                        because: Because::Override {
                                            supersedes: IdiomRuleId("kde.menu.group-with-noun-is-top-level"),
                                            reason: "a specimen is only ever a herbarium's",
                                            cites: ARK_PART,
                                        },
                                    }),
                                    placed_by: KdeRcFile::Ours,
                                    because: rule("kde.menu.by-group", ARK_PART),
                                },
                                line(),
                                ours("properties"),
                            ],
                            because: rule("kde.menu.group-with-noun-is-top-level", ARK_PART),
                        },
                        KdeMenuPlan {
                            name: text!("settings"),
                            title: None,
                            entries: list![
                                ours("show-details"),
                                by_the_standards("options_show_menubar"),
                                by_the_standards("switch_application_language"),
                                by_the_standards("options_configure_keybinding"),
                                by_the_standards("options_configure_toolbars"),
                                by_the_standards("options_configure"),
                            ],
                            because: rule("kde.menu.standard-place", STANDARDS),
                        },
                        KdeMenuPlan {
                            name: text!("help"),
                            title: None,
                            entries: list![
                                by_the_standards("help_contents"),
                                by_the_standards("help_whats_this"),
                                by_the_standards("open_kcommand_bar"),
                                by_the_standards("help_report_bug"),
                                by_the_standards("help_donate"),
                                by_the_standards("help_about_app"),
                                by_the_standards("help_about_kde"),
                            ],
                            because: rule("kde.menu.standard-place", STANDARDS),
                        },
                    ],
                    tool_bars: list![KdeToolBarPlan {
                        name: text!("mainToolBar"),
                        title: None,
                        entries: list![
                            on_tool_bar(button("file_open"), KdeRcFile::Standards, rule("kde.toolbar.standard-place", STANDARDS)),
                            on_tool_bar(button("edit_find"), KdeRcFile::Standards, rule("kde.toolbar.standard-place", STANDARDS)),
                            on_tool_bar(button("add-specimens"), KdeRcFile::Ours, rule("kde.toolbar.in-view", ARK_PART)),
                            on_tool_bar(KdeToolBarItem::Separator, KdeRcFile::Ours, rule("kde.toolbar.in-view", ARK_PART)),
                            on_tool_bar(
                                KdeToolBarItem::Action {
                                    name: KdeActionName(text!("export-to")),
                                    priority: KdeToolBarPriority::Low,
                                },
                                KdeRcFile::Ours,
                                rule("kde.toolbar.if-room-is-icon-only", "docs/research/kde.md §1.2")
                            ),
                            on_tool_bar(KdeToolBarItem::Spacer, KdeRcFile::Ours, rule("kde.toolbar.hamburger-last", ARK_PART)),
                            KdeToolBarEntry {
                                item: button("hamburger_menu"),
                                placed_by: KdeRcFile::Ours,
                                shown_when: KdePlanCondition::MenuBarHidden,
                                because: rule("kde.toolbar.hamburger-last", ARK_PART),
                            },
                        ],
                        because: rule("kde.toolbar.main", ARK_PART),
                    }],
                    because: rule("kde.window.setup-gui", ARK_WINDOW),
                }),
                default_width: 800,
                default_height: 600,
                parts: list![
                    KdePartPlan {
                        part: PART_SPECIMENS,
                        realised_as: KdePartRealisation::TreeView(KdeTreeViewPlan {
                            collection: SPECIMENS,
                            shows: KdeCollectionExtent::Tree,
                            columns: list![
                                column(COLUMN_NAME, "name", KdeColumnWidth::Contents { rows_looked_at: KdeRowsLookedAt::AtMost { rows: 500 }, least_characters: 16 }, true, true),
                                column(COLUMN_SCAN_SIZE, "scan-size", KdeColumnWidth::WidestOfFormat, false, true),
                                column(COLUMN_COLLECTED, "collected", KdeColumnWidth::WidestOfFormat, false, true),
                                column(COLUMN_KIND, "kind", KdeColumnWidth::Characters(16), false, false),
                            ],
                            activation: HerbariumAction::ViewSpecimen.id(),
                            activation_gesture: KdeActivationGesture::SystemSetting,
                            context_menu: Some(KdeMenuPlan {
                                name: text!("context_menu"),
                                title: None,
                                entries: list![ours("view-specimen"), ours("export-to"), ours("export-here"), line(), ours("deletefile")],
                                because: rule("kde.context-menu.selection-actions", ARK_PART),
                            }),
                            opens_a_lone_folder: true,
                            elides: KdeTextElide::Middle,
                            scrolls_by: KdeScrollStep::Pixels,
                            reveals: KdeCurrentRowReveal::StartOfColumn,
                            outward_arrow_on_open_folder: KdeOutwardArrowOnOpenFolder::ToolkitsOwn,
                            empty: KdeViewWithoutRowsPlan {
                                document_is_empty: PlanTold::Told(KdeViewPlaceholderPlan { text: words("Herbarium is empty"), because: rule("kde.collection.empty-view-says-so", IDIOMS) }),
                                folder_is_empty: PlanTold::NotTold(rule("kde.collection.a-tree-is-in-no-folder", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                                not_all_was_read: PlanTold::NotTold(rule("kde.collection.leaves-an-unread-rest-to-its-notice", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                            },
                            sort_offer: PlannedSortOffer::EverySortable,
                            column_memory: Some(PlannedColumnMemory {
                                remembered_as: text!("specimen-list-columns"),
                                widths: PlannedWidthMemory::Kept,
                                reset: words("Reset Columns"),
                                because: rule("kde.collection.columns-remembered", IDIOMS),
                            }),
                        }),
                        because: rule("kde.part.collection", ARK_PART),
                    },
                    KdePartPlan {
                        part: PART_LOCATION,
                        realised_as: KdePartRealisation::NotRealisedHere,
                        because: rule("kde.part.location-in-tree", ARK_PART),
                    },
                    KdePartPlan {
                        part: PART_FILTER,
                        realised_as: KdePartRealisation::FilterBar {
                            placeholder: words("Search").with_ellipsis(),
                            close: words("Hide Search Bar"),
                            leads_to_the_view: list![KdeKeySequence(text!("Down"))],
                            ignoring_case: true,
                            opens_folders_up_to: Some(50_000),
                            partly_shown: Some(KdePartlyShownPlan {
                                stands_for: KdeFolderOnTheWay::IsTheWholeFolder,
                                text: platform_says("{files} of {total} files"),
                                text_of_one: platform_says("{files} of {total} file"),
                                in_a_cell: Some(KdeFilesNotShownCell {
                                    column: COLUMN_SCAN_SIZE,
                                    text: platform_says("{more_files}"),
                                    because: rule("kde.filter.folder-on-the-way-brings-more", IDIOMS),
                                }),
                                because: rule("kde.filter.folder-on-the-way-is-whole", IDIOMS),
                            }),
                            nothing_found: KdeViewPlaceholderPlan { text: words("No items matching the search"), because: rule("kde.filter.says-if-nothing-found", IDIOMS) },
                            nothing_found_in_what_was_read: PlanTold::Told(KdeViewPlaceholderPlan { text: words("No items matching the search"), because: rule("kde.filter.says-so-though-not-all-was-read", IDIOMS) }),
                        },
                        because: rule("kde.part.filter", ARK_PART),
                    },
                    KdePartPlan {
                        part: PART_DETAILS,
                        realised_as: KdePartRealisation::InfoPanel {
                            title: words("Information"),
                            shown_at_first: true,
                            characters_at_first: 29,
                            icon_size: 48,
                            several_selected: Some(words("{count} items selected")),
                            icon_of_several: KdeIconName(text!("dialog-information")),
                            values: KdeFactValueLines::AsManyAsItTakes,
                            facts: list![
                                KdeFactPlan { fact: FactId("curator"), label: title("curator"), value: Some(KdeFactValueLines::AsManyAsItTakesBrokenAnywhere { most_lines_in_sight: 12, without_its_middle_if_longer_than_a_tool_tip: true }), place: KdeFactValuePlace::BelowItsLabel },
                                KdeFactPlan { fact: FactId("total-size"), label: title("total-size"), value: Some(KdeFactValueLines::OneLineCutInItsMiddle), place: KdeFactValuePlace::BesideItsLabel },
                            ],
                        },
                        because: rule("kde.part.detail-in-browser", "https://invent.kde.org/utilities/ark/-/blob/master/part/part.cpp"),
                    },
                    KdePartPlan {
                        part: PART_NOTHING_OPEN,
                        realised_as: KdePartRealisation::WelcomePage(KdeWelcomePagePlan {
                            shown_when: PlanPlaceholderCondition::NoDocument,
                            icon: KdeIconName(text!("package-x-generic")),
                            heading: title("nothing-open"),
                            explanation: Some(told("nothing-open", true)),
                            button: Some(KdeActionName(text!("file_open"))),
                        }),
                        because: rule("kde.part.placeholder", ARK_WINDOW),
                    },
                    KdePartPlan {
                        part: PART_UNREADABLE,
                        realised_as: KdePartRealisation::Unreadable(KdeUnreadablePlan {
                            heading: title("herbarium-unreadable"),
                            incomplete: title("herbarium-incomplete"),
                            button: Some(KdeActionName(text!("file_open"))),
                            way_past: None,
                        }),
                        because: rule("kde.part.unreadable", "https://invent.kde.org/utilities/ark/-/blob/master/part/part.cpp"),
                    },
                    KdePartPlan {
                        part: PART_IN_DOUBT,
                        realised_as: KdePartRealisation::InDoubt(KdeInDoubtPlan {
                            message_type: KdeMessageType::Warning,
                            described_in_more_than_one_way: told("herbarium-in-doubt", true),
                            opened_though_damaged: told("herbarium-though-damaged", true),
                            closable: false,
                        }),
                        because: rule("kde.part.in-doubt", "https://api.kde.org/kmessagewidget.html"),
                    },
                    KdePartPlan {
                        part: PART_LOCKED,
                        realised_as: KdePartRealisation::MessageWidget(KdeMessageWidgetPlan {
                            shown_when: LOCKED.id(),
                            message_type: KdeMessageType::Information,
                            text: told("herbarium-is-locked", true),
                            closable: true,
                            button: Some(KdeActionName(text!("unlock"))),
                        }),
                        because: rule("kde.part.notice", IDIOMS),
                    },
                ],
                housing: Some(KdeWindowHousingPlan {
                    housing: KdeHousing::Tabs(KdeTabsPlan {
                        placement: diogenes_plan::DocumentPlacementPlan {
                            asked_in_a_window: diogenes_plan::DocumentPlacement::SameWindow,
                            rest_of_a_request: diogenes_plan::DocumentPlacement::SameWindow,
                        },
                        detach: KdeActionName(text!("detach_tab")),
                        merge_all: KdeActionName(text!("merge_all_windows")),
                        tab_menu: list![KdeTabMenuItem { does: KdeTabCommand::Close, label: words("Close Tab"), icon: Some(KdeIconName(text!("tab-close"))) }],
                        names: KdeTabNamesPlan { longest: 40, elides: KdeTextElide::Right, have_access_keys: false, because: rule("kde.window.tab-names-cut-and-without-keys", IDIOMS) },
                        before_closing_several: KdeBeforeClosingSeveral::Ask(KdeCloseSeveralPlan {
                            title: words("Confirm Close"),
                            message: platform_says("You have multiple tabs open in this window. Are you sure you want to close it?"),
                            close_window: KdeGuiItem::Custom { label: words("Close Window"), icon: Some(KdeIconName(text!("window-close"))) },
                            close_tab: KdeGuiItem::Custom { label: words("Close Current Tab"), icon: Some(KdeIconName(text!("tab-close"))) },
                            do_not_ask_again: words("Do not ask again"),
                            remembered_as: text!("CloseWindowWithSeveralTabs"),
                            because: rule("kde.window.asks-before-closing-tabs", "docs/decisions/0021-windows-tabs-documents.md section 5"),
                        }),
                    }),
                    because: rule("kde.window.shared-by-tabs", "docs/decisions/0021-windows-tabs-documents.md section 2"),
                }),
                because: rule("kde.window.browser", IDIOMS),
            },
            KdeWindowPlan {
                scene: SCENE_PROPERTIES,
                frame: KdeWindowFrame::Dialog { title: words("Properties for {document}") },
                default_width: 420,
                default_height: 400,
                parts: list![KdePartPlan {
                    part: PART_PROPERTIES,
                    realised_as: KdePartRealisation::FormRows { values: KdeFactValueLines::AsManyAsItTakes, facts: list![KdeFactPlan { fact: FactId("curator"), label: title("curator"), value: None, place: KdeFactValuePlace::BesideItsLabel }] },
                    because: rule("kde.part.detail-in-fact-sheet", "https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/propertiesdialog.ui"),
                }],
                housing: None,
                because: rule("kde.window.fact-sheet", "https://invent.kde.org/utilities/ark/-/blob/master/kerfuffle/propertiesdialog.ui"),
            },
        ],
        empty_start: KdeEmptyStartPlan { window: SCENE_BROWSER, because: rule("kde.start.browser-with-placeholder", ARK_WINDOW) },
        gathering: list![
            KdeGatheringPlan {
                action: HerbariumAction::Open.id(),
                dialog: KdeGatheringDialog::FileDialog(KdeFileDialogPlan {
                    param: PARAM_FILE,
                    mode: KdeFileDialogMode::ExistingFile,
                    offers: KdeFileFilter::Documents(list![HERBARIUM]),
                    title: words("Open Herbarium"),
                    accept_label: None,
                }),
                because: rule("kde.gather.file", ARK_WINDOW),
            },
            KdeGatheringPlan {
                action: HerbariumAction::AddSpecimens.id(),
                dialog: KdeGatheringDialog::FileWidgetWithOptions {
                    file: KdeFileDialogPlan {
                        param: PARAM_SOURCES,
                        mode: KdeFileDialogMode::ExistingFiles,
                        offers: KdeFileFilter::Anything,
                        title: title("add-specimens"),
                        accept_label: None,
                    },
                    options: list![],
                },
                because: rule("kde.gather.file-with-options", "docs/decisions/0004-kde-frontend.md \"Consequences\""),
            },
            KdeGatheringPlan {
                action: HerbariumAction::ExportTo.id(),
                dialog: KdeGatheringDialog::FileDialog(KdeFileDialogPlan {
                    param: PARAM_DESTINATION,
                    mode: KdeFileDialogMode::Directory,
                    offers: KdeFileFilter::Anything,
                    title: title("export-to"),
                    accept_label: Some(title("export-to")),
                }),
                because: rule("kde.gather.file", ARK_WINDOW),
            },
            KdeGatheringPlan {
                action: HerbariumAction::Unlock.id(),
                dialog: KdeGatheringDialog::PasswordDialog { param: PARAM_PASSWORD, prompt: title("password") },
                because: rule("kde.gather.secret", "docs/decisions/0004-kde-frontend.md D1.5"),
            },
        ],
        consequences: list![KdeConsequencePlan {
            action: HerbariumAction::Discard.id(),
            before: KdeBeforeConsequence::Ask(KdeMessageBoxPlan {
                kind: KdeMessageBoxKind::Warning,
                title: words("Delete Specimens"),
                text: KdeMessageBoxText::Message(platform_says("Deleting these specimens is not undoable. Are you sure you want to do this?")),
                dangerous: true,
                buttons: list![
                    KdeMessageBoxButton {
                        position: KdeMessageBoxPosition::Primary,
                        answer: KdeMessageBoxAnswer::Proceed,
                        gui_item: KdeGuiItem::StandardDelete,
                    },
                    KdeMessageBoxButton {
                        position: KdeMessageBoxPosition::Cancel,
                        answer: KdeMessageBoxAnswer::Dismiss,
                        gui_item: KdeGuiItem::StandardCancel,
                    },
                ],
            }),
            because: rule("kde.consequence.ask", "https://invent.kde.org/utilities/ark/-/blob/master/part/part.cpp"),
        }],
        questions: list![KdeQuestionPlan {
            question: HerbariumQuestion::UnknownSpecies.id(),
            message_box: KdeMessageBoxPlan {
                kind: KdeMessageBoxKind::Question,
                title: title("keep-unknown-species"),
                text: KdeMessageBoxText::Message(told("unknown-species", true)),
                dangerous: false,
                buttons: list![
                    KdeMessageBoxButton {
                        position: KdeMessageBoxPosition::Primary,
                        answer: KdeMessageBoxAnswer::Choose(HerbariumChoice::KeepAsUnknown.id()),
                        gui_item: KdeGuiItem::Custom { label: title("keep-as-unknown").with_access_key('k'), icon: None },
                    },
                    KdeMessageBoxButton {
                        position: KdeMessageBoxPosition::Secondary,
                        answer: KdeMessageBoxAnswer::Choose(HerbariumChoice::DropSpecimens.id()),
                        gui_item: KdeGuiItem::Custom {
                            label: title("drop-specimens").with_access_key('d'),
                            icon: Some(KdeIconName(text!("edit-delete"))),
                        },
                    },
                    KdeMessageBoxButton {
                        position: KdeMessageBoxPosition::Cancel,
                        answer: KdeMessageBoxAnswer::Choose(HerbariumChoice::CancelAdding.id()),
                        gui_item: KdeGuiItem::StandardCancel,
                    },
                ],
            },
            because: rule("kde.question.button-roles", "https://invent.kde.org/frameworks/kwidgetsaddons/-/blob/master/src/kmessagebox.h"),
        }],
        jobs: list![
            job(HerbariumOperation::Open, "opening", "open", None),
            job(HerbariumOperation::AddSpecimens, "updating", "update", Some(title("add-anyway").with_access_key('a'))),
            job(HerbariumOperation::Export, "exporting", "export", Some(title("export-anyway").with_access_key('e'))),
            job(HerbariumOperation::Discard, "discarding", "discard", None),
        ],
        job_questions: KdeJobQuestionsPlan {
            name_taken: KdeNameTakenPlan {
                title: words("File Already Exists"),
                refused_title: words("Name Cannot Be Used"),
                source: KdeNameTakenSource::UnderTheDocument,
                cancel: KdeJobQuestionCancel::StopJob,
                because: rule("kde.job.name-taken", IDIOMS),
            },
            name_taken_by_a_folder: KdeNameTakenByAFolderPlan { title: words("Already Exists as Folder"), because: rule("kde.job.name-taken-by-a-folder", IDIOMS) },
            password: KdeJobPasswordPlan {
                prompt_for_entry: platform_says("“{item}” in “{worked_on}” is password protected."),
                prompt_for_the_whole: platform_says("“{worked_on}” is password protected."),
                after_a_wrong_one: platform_says("Incorrect password, please try again."),
                cancel: KdeJobQuestionCancel::Dismiss,
                because: rule("kde.job.password", IDIOMS),
            },
            entry_failed: KdeEntryFailedPlan { cancel: KdeJobQuestionCancel::StopJob, because: rule("kde.job.entry-failed", IDIOMS) },
            go_ahead: KdeGoAheadPlan {
                message_box: KdeMessageBoxPlan {
                    kind: KdeMessageBoxKind::Warning,
                    title: words("Make {folders} Folders?"),
                    text: KdeMessageBoxText::Message(platform_says("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    dangerous: true,
                    buttons: list![
                        KdeMessageBoxButton {
                            position: KdeMessageBoxPosition::Primary,
                            answer: KdeMessageBoxAnswer::Proceed,
                            gui_item: KdeGuiItem::Custom { label: words("{go_on}"), icon: Some(KdeIconName(text!("arrow-right"))) },
                        },
                        KdeMessageBoxButton { position: KdeMessageBoxPosition::Cancel, answer: KdeMessageBoxAnswer::Dismiss, gui_item: KdeGuiItem::StandardCancel },
                    ],
                },
                about: words("{activity} “{worked_on}”"),
                text_of_one: platform_says("One item from “{worked_on}” makes {folders} folders that it does not list. Removing so many can take a long time."),
                so_far: KdeGoAheadWords { title: words("Make More Than {folders} Folders?"), text: platform_says("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."), text_of_one: Some(platform_says("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list.")) },
                lacks_bytes: KdeGoAheadWords { title: words("Not Enough Space"), text: platform_says("This takes {needed}, and “{destination}” has {free} free."), text_of_one: None },
                lacks_files: KdeGoAheadWords { title: words("Too Many Files for the Disk"), text: platform_says("This makes {needed} files and folders, and “{destination}” has room for {free} more."), text_of_one: Some(platform_says("This makes one file or folder, and “{destination}” has room for {free} more.")) },
                cancel: KdeJobQuestionCancel::StopJob,
                because: rule("kde.job.asks-before-too-much", "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4"),
            },
            while_unanswered: words("Waiting for an answer"),
        },
        job_line: PlanJobLineOrder { steps: list![
            step(JobCircumstance::ToldToStop, PlanJobLineAnswer::Silent, rule("kde.job.has-no-line-once-told-to-stop", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::CleaningUp, PlanJobLineAnswer::Told, rule("kde.job.says-first-that-it-cleans-up", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::AsksSomething, PlanJobLineAnswer::Told, rule("kde.job.says-that-it-waits-for-an-answer", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::Queued, PlanJobLineAnswer::Told, rule("kde.job.says-why-it-has-not-begun", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::StandsStill, PlanJobLineAnswer::Silent, rule("kde.job.has-no-line-for-a-pause-yet", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::MakesFolders, PlanJobLineAnswer::Told, rule("kde.job.counts-folders-while-making-them", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::HasAmounts, PlanJobLineAnswer::PassedOver, rule("kde.job.leaves-amounts-to-the-tracker", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
            step(JobCircumstance::Stalled, PlanJobLineAnswer::PassedOver, rule("kde.job.has-no-line-for-a-stall-yet", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
        ] },
        cleaning_up: words("Cleaning up…"),
        queued: KdeJobQueuedWords {
            at_once: words("Waiting for other tasks"),
            same_device: words("Waiting for another task on the same disk"),
            unfinished: words("Waiting for tasks that are paused or need attention"),
        },
        making_folders: KdeJobMakingFoldersWords {
            of_a_known_total: words("Making folders: {done} of {total}"),
            of_an_unknown_total: words("Making folders: {done}"),
            bar_measures: KdeJobUnit::Directories,
        },
        job_endings: KdeJobEndingsPlan {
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
            line: words("“{worked_on}”: {message}"),
            left_behind_title: KdeTitleOfWorkedOn { named: words("Unfinished Files from {worked_on}"), nameless: words("Unfinished Files") },
            message: KdeJobEndMessagePlan {
                if_something_is_missing: KdeMessageType::Warning,
                if_only_names_differ: KdeMessageType::Information,
                if_as_chosen: KdeMessageType::Information,
                if_things_were_left: KdeMessageType::Information,
                details: words("Details"),
                details_icon: KdeIconName(text!("documentinfo")),
                because: rule("kde.job.end-is-a-message-in-the-window", "docs/decisions/0033-finished-with-remarks.md section 5"),
            },
            report: KdeJobReportPlan {
                title: KdeTitleOfWorkedOn { named: words("Details for {worked_on}"), nameless: words("Details") },
                text: platform_says("Not everything in “{worked_on}” is as you asked."),
                now_called: platform_says("It is now “{name}”."),
                not_named_one: platform_says("One more is not named here."),
                not_named_many: platform_says("{count} more are not named here."),
                because: rule("kde.job.report-is-a-list-in-a-message-box", "docs/decisions/0033-finished-with-remarks.md section 5"),
            },
            leftover: KdeLeftoverMessagePlan {
                message_type: KdeMessageType::Information,
                heading: words("Unfinished files were left behind"),
                will_try_again: platform_says("The app will try again when it next starts."),
                folder_not_there: platform_says("Look for the disk that these folders are on."),
                given_up: platform_says("Remove them yourself."),
                open_folder: words("Open Folder"),
                open_folder_icon: KdeIconName(text!("folder-open")),
                because: rule("kde.job.leftovers-are-a-message", "docs/decisions/0033-finished-with-remarks.md section 6"),
            },
            because: rule("kde.job.says-how-it-ended", ARK_PART),
        },
        not_done: KdeNotDonePlan {
            title: KdeTitleOfWorkedOn { named: words("Could Not {act} {worked_on}"), nameless: words("Could Not {act}") },
            because: rule("kde.job.box-says-what-came-of-it", "docs/decisions/0059-the-title-of-kdes-report.md"),
        },
        refusals: KdeRefusalsPlan {
            line: words("“{name}”: {message}"),
            several: platform_says("These were not done:"),
            settings_not_saved: platform_says("These settings could not be saved:"),
            mistake: platform_says("That is a mistake in this app. Its log says more."),
            setting_not_written: KdeSettingNotWrittenPlan {
                disk_full: words("the disk is full"),
                disk_read_only: words("the disk is read-only"),
                not_allowed: words("“{folder}” is not yours"),
                no_folder: words("“{folder}” is not there"),
                folder: words("“{folder}”: {error}"),
                file: words("“{file}” is in the way"),
                gone_again: words("it went away again"),
                not_in_time: words("it took more than {seconds} s"),
                not_known: words("it is not known"),
                not_said: words("nobody knows why"),
                because: rule("kde.refusal.why-a-setting-was-not-saved", "docs/decisions/0045-how-settings-live.md section 3"),
            },
            because: rule("kde.refusal.message-box", "docs/decisions/0030-refusals-nobody-waits-for.md item 4"),
        },
        settings: Some(KdeSettingsPlan {
            taken: KdeSettingsTaken::OnApply,
            face: KdePageDialogFace::Auto,
            has_help: false,
            least_width: 540,
            pages: list![KdeSettingsPagePlan {
                page: PAGE_EXPORT,
                title: title("exporting"),
                icon: KdeIconName(text!("archive-extract")),
                groups: list![
                    KdeSettingsGroupPlan {
                        title: Some(sentence("scans")),
                        rows: list![
                            KdeSettingRowPlan {
                                setting: SETTING_RESOLUTION.id(),
                                control: KdeSettingControl::SpinBox,
                                label: sentence("resolution"),
                                explanation: None,
                                because: rule("kde.settings.number-is-exact", IDIOMS),
                            },
                            KdeSettingRowPlan {
                                setting: SETTING_WITH_NOTES.id(),
                                control: KdeSettingControl::CheckBox,
                                label: sentence("with-notes"),
                                explanation: Some(platform_says("Notes are kept beside each scan.")),
                                because: rule("kde.settings.check-box-until-applied", IDIOMS),
                            },
                        ],
                    },
                    KdeSettingsGroupPlan {
                        title: None,
                        rows: list![
                            KdeSettingRowPlan {
                                setting: SETTING_CONTENT,
                                control: KdeSettingControl::RadioButtons {
                                    choices: list![KdeSettingChoicePlan { choice: HerbariumChoice::Scans.id(), label: sentence("scans") }],
                                },
                                label: sentence("content"),
                                explanation: None,
                                because: rule("kde.settings.few-choices-in-sight", IDIOMS),
                            },
                            KdeSettingRowPlan {
                                setting: SETTING_FOLDER,
                                control: KdeSettingControl::FolderRequester { none: words("No folder chosen") },
                                label: sentence("destination"),
                                explanation: None,
                                because: rule("kde.settings.folder-is-requested", IDIOMS),
                            },
                            KdeSettingRowPlan {
                                setting: SETTING_CAPTION,
                                control: KdeSettingControl::LineEdit,
                                label: sentence("label"),
                                explanation: None,
                                because: rule("kde.settings.text-is-typed", IDIOMS),
                            },
                        ],
                    },
                ],
            }],
            locked: platform_says("The administrator of this system has set this."),
            no_storage: platform_says("Settings cannot be changed, because they cannot be stored."),
            no_storage_type: KdeMessageType::Warning,
            because: rule("kde.settings.config-dialog", ARK_WINDOW),
        }),
        row_in_doubt: KdeRowInDoubtPlan {
            emblem: KdeIconName(text!("emblem-warning")),
            description: platform_says("Two things are said about this specimen."),
            because: rule("kde.collection.emblem-if-in-doubt", "docs/decisions/0024-contradictory-archives.md item 3"),
        },
        spelled_name: KdeSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: rule("kde.collection.spells-out-what-is-hidden", "docs/decisions/0071-a-name-that-cannot-be-seen.md"),
        },
        log: KdeLogPlan { category: text!("org.example.herbarium"), because: rule("kde.log.a-category-of-its-own", IDIOMS) },
        setting_defaults: list![
            SettingDefaultPlan { setting: SETTING_RESOLUTION.id(), value: ParamConstant::Number(300), because: rule("kde.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_WITH_NOTES.id(), value: ParamConstant::Flag(false), because: rule("kde.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CONTENT, value: ParamConstant::Choice(HerbariumChoice::Scans.id()), because: rule("kde.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_FOLDER, value: ParamConstant::NoDirectoryChosen, because: rule("kde.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CAPTION, value: ParamConstant::Text(""), because: rule("kde.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_TRUSTED_SOURCES, value: ParamConstant::Text(""), because: rule("kde.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
        ],
        // Its Quit closes one window.
        quit_with_jobs: None,
        quit_from_outside: KdeQuitFromOutsidePlan {
            asks_before_closing_several: false,
            because: rule("kde.quit.nobody-to-ask-over-dbus", "docs/decisions/0027-jobs-outliving-windows.md item 5"),
        },
        automation: KdeAutomationPlan {
            interface: text!("org.example.Herbarium"),
            object_path: text!("/Herbarium"),
            methods: list![
                KdeDbusMethod { operation: HerbariumOperation::Open.id(), member: text!("open") },
                KdeDbusMethod { operation: HerbariumOperation::AddSpecimens.id(), member: text!("addSpecimens") },
                KdeDbusMethod { operation: HerbariumOperation::Export.id(), member: text!("export") },
                KdeDbusMethod { operation: HerbariumOperation::Discard.id(), member: text!("discard") },
                KdeDbusMethod { operation: HerbariumOperation::Unlock.id(), member: text!("unlock") },
            ],
            because: rule("kde.automation.dbus-names", "docs/decisions/0004-kde-frontend.md D5.5"),
        },
    }
}
