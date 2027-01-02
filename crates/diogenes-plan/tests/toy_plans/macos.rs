// The herbarium on macOS. See `mod.rs`.
{
    use diogenes_plan::macos::*;

    const MENU_BAR: &str = "https://developer.apple.com/design/human-interface-guidelines/the-menu-bar";
    const TOOLBARS: &str = "https://developer.apple.com/design/human-interface-guidelines/toolbars";
    const ALERTS: &str = "https://developer.apple.com/design/human-interface-guidelines/alerts";
    const CHECKLIST: &str = "docs/research/macos.md §1.3";
    const OUTLIVING: &str = "docs/decisions/0027-jobs-outliving-windows.md";
    const REMARKS: &str = "docs/decisions/0033-finished-with-remarks.md section 5";
    const SCRIPTING: &str = "docs/decisions/0006-macos-frontend.md D5";

    const COMMAND: MacosKeyEquivalent = MacosKeyEquivalent { key: ' ', command: true, shift: false, option: false, control: false };

    helper! {
        fn command(key: char) -> Option<MacosKeyEquivalent> {
            Some(MacosKeyEquivalent { key, ..COMMAND })
        }
    }
    helper! {
        fn action(
            action: HerbariumAction,
            label: PlanLabel,
            key_equivalent: Option<MacosKeyEquivalent>,
            effect: MacosActionEffect,
            because: Because,
        ) -> MacosActionPlan {
            MacosActionPlan {
                action: action.id(),
                label,
                symbol: None,
                key_equivalent,
                selector: if matches!(action, HerbariumAction::Open) { MacosActionSelector::OpenDocument } else { MacosActionSelector::Dispatch },
                effect,
                because,
            }
        }
    }
    helper! {
        fn chosen(action: HerbariumAction) -> MacosMenuItemPlan {
            MacosMenuItemPlan {
                item: MacosMenuItem::Action(action.id()),
                made_by: if matches!(action, HerbariumAction::OpenRecent) { MacosMenuItemMaker::AppKit } else { MacosMenuItemMaker::Realiser },
                because: rule("macos.menu.by-role-else-group", MENU_BAR),
            }
        }
    }
    helper! {
        fn supplied(item: MacosCatalogItem, label: PlanLabel, key_equivalent: Option<MacosKeyEquivalent>) -> MacosMenuItemPlan {
            MacosMenuItemPlan {
                item: MacosMenuItem::Catalog(MacosCatalogItemPlan { item, label, key_equivalent }),
                made_by: MacosMenuItemMaker::Realiser,
                because: rule("macos.menu.standard-items", MENU_BAR),
            }
        }
    }
    helper! {
        fn line() -> MacosMenuItemPlan {
            MacosMenuItemPlan {
                item: MacosMenuItem::Separator,
                made_by: MacosMenuItemMaker::Realiser,
                because: rule("macos.menu.standard-items", MENU_BAR),
            }
        }
    }
    helper! {
        fn answers(answer: MacosAlertAnswer, label: &'static str, is_destructive: bool, key: MacosAlertKey) -> MacosAlertButton {
            MacosAlertButton { answer, label: words(label), is_destructive, key }
        }
    }
    helper! {
        fn column(column: ColumnId, key: &'static str, width: u32, is_first: bool, initially_visible: bool) -> MacosColumnPlan {
            MacosColumnPlan {
                column,
                title: title(key),
                width,
                takes_extra_width: is_first,
                shows_icon: is_first,
                initially_visible,
                because: rule("macos.column.by-value-type", CHECKLIST),
            }
        }
    }
    helper! {
        fn setting(setting: SettingId, key: &'static str, control: MacosSettingControl) -> MacosSettingRowPlan {
            MacosSettingRowPlan {
                setting,
                control,
                label: sentence(key),
                explanation: None,
                because: rule("macos.settings.control-by-type", CHECKLIST),
            }
        }
    }
    helper! {
        fn job(operation: HerbariumOperation, activity: &'static str, go_on: Option<PlanLabel>) -> MacosJobPlan {
            MacosJobPlan {
                operation: operation.id(),
                activity: title(activity),
                go_on,
                with_window: list![MacosJobSurface::WindowProgressBar, MacosJobSurface::DockTileProgress],
                without_window: list![MacosJobSurface::ProgressWindow, MacosJobSurface::UserNotification],
                because: rule("macos.job.window-else-progress-window", CHECKLIST),
            }
        }
    }
    helper! {
        fn verb(operation: HerbariumOperation, name: &'static str, event: &'static [u8; 4]) -> MacosScriptCommandPlan {
            MacosScriptCommandPlan {
                operation: operation.id(),
                name: text!(name),
                code: AppleEventCode { class: FourCharCode(*b"Herb"), event: FourCharCode(*event) },
                because: rule("macos.scripting.command-per-operation", SCRIPTING),
            }
        }
    }

    MacosPlan {
        actions: list![
            action(
                HerbariumAction::Open,
                words("Open").with_ellipsis(),
                command('o'),
                MacosActionEffect::StoreOnly,
                rule("macos.action.standard", MENU_BAR)
            ),
            action(
                HerbariumAction::OpenRecent,
                words("Open Recent"),
                None,
                MacosActionEffect::OpenRecentMenu,
                rule("macos.action.standard", MENU_BAR)
            ),
            action(HerbariumAction::Close, words("Close"), command('w'), MacosActionEffect::PerformClose, rule("macos.action.standard", MENU_BAR)),
            action(
                HerbariumAction::Quit,
                words("Quit Herbarium"),
                command('q'),
                MacosActionEffect::Terminate,
                rule("macos.action.standard", MENU_BAR)
            ),
            action(
                HerbariumAction::About,
                words("About Herbarium"),
                None,
                MacosActionEffect::OrderFrontAboutPanel,
                rule("macos.action.standard", MENU_BAR)
            ),
            action(
                HerbariumAction::Preferences,
                words("Settings").with_ellipsis(),
                command(','),
                MacosActionEffect::ShowSettingsWindow,
                rule("macos.action.standard", MENU_BAR)
            ),
            MacosActionPlan {
                action: HerbariumAction::AddSpecimens.id(),
                label: title("add-specimens").with_ellipsis(),
                symbol: Some(MacosSymbolName(text!("plus"))),
                key_equivalent: Some(MacosKeyEquivalent { key: 'a', shift: true, ..COMMAND }),
                selector: MacosActionSelector::Dispatch,
                effect: MacosActionEffect::StoreOnly,
                because: rule("macos.action.named", MENU_BAR),
            },
            MacosActionPlan {
                action: HerbariumAction::ExportTo.id(),
                label: title("export-to").with_ellipsis(),
                symbol: Some(MacosSymbolName(text!("square.and.arrow.up"))),
                key_equivalent: None,
                selector: MacosActionSelector::Dispatch,
                effect: MacosActionEffect::StoreOnly,
                because: rule("macos.action.named", MENU_BAR),
            },
            action(HerbariumAction::ExportHere, title("export-here"), None, MacosActionEffect::StoreOnly, rule("macos.action.named", MENU_BAR)),
            action(HerbariumAction::ViewSpecimen, title("view-specimen"), None, MacosActionEffect::StoreOnly, rule("macos.action.named", MENU_BAR)),
            action(
                HerbariumAction::Discard,
                words("Delete").with_ellipsis(),
                command('\u{8}'),
                MacosActionEffect::StoreOnly,
                rule("macos.action.standard", MENU_BAR)
            ),
            action(
                HerbariumAction::Unlock,
                title("unlock").with_ellipsis(),
                None,
                MacosActionEffect::StoreOnly,
                rule("macos.action.named", MENU_BAR)
            ),
            action(
                HerbariumAction::Properties,
                words("Get Info"),
                command('i'),
                MacosActionEffect::ShowWindow(SCENE_PROPERTIES),
                rule("macos.action.standard", MENU_BAR)
            ),
            action(
                HerbariumAction::Find,
                words("Find").with_ellipsis(),
                command('f'),
                MacosActionEffect::FocusSearchField(PART_FILTER),
                rule("macos.action.standard", MENU_BAR)
            ),
            action(HerbariumAction::ShowDetails, title("show-details"), None, MacosActionEffect::StoreOnly, rule("macos.action.named", MENU_BAR)),
        ],
        menu_bar: MacosMenuBarPlan {
            menus: list![
                MacosMenuPlan {
                    role: MacosMenuRole::Application,
                    title: words("Herbarium"),
                    items: list![
                        chosen(HerbariumAction::About),
                        line(),
                        chosen(HerbariumAction::Preferences),
                        line(),
                        supplied(MacosCatalogItem::Services, words("Services"), None),
                        line(),
                        supplied(MacosCatalogItem::HideApplication, words("Hide Herbarium"), command('h')),
                        supplied(
                            MacosCatalogItem::HideOthers,
                            words("Hide Others"),
                            Some(MacosKeyEquivalent { key: 'h', option: true, ..COMMAND })
                        ),
                        supplied(MacosCatalogItem::ShowAll, words("Show All"), None),
                        line(),
                        chosen(HerbariumAction::Quit),
                    ],
                    because: rule("macos.menu.skeleton", MENU_BAR),
                },
                MacosMenuPlan {
                    role: MacosMenuRole::Ordinary,
                    title: words("File"),
                    items: list![
                        chosen(HerbariumAction::Open),
                        chosen(HerbariumAction::OpenRecent),
                        line(),
                        chosen(HerbariumAction::Close),
                        supplied(MacosCatalogItem::RenameDocument, words("Rename").with_ellipsis(), None),
                        supplied(MacosCatalogItem::MoveDocument, words("Move To").with_ellipsis(), None),
                        line(),
                        chosen(HerbariumAction::Properties),
                    ],
                    because: rule("macos.menu.skeleton", MENU_BAR),
                },
                MacosMenuPlan {
                    role: MacosMenuRole::Ordinary,
                    title: words("Edit"),
                    items: list![
                        supplied(MacosCatalogItem::Undo, words("Undo"), command('z')),
                        supplied(MacosCatalogItem::Redo, words("Redo"), Some(MacosKeyEquivalent { key: 'z', shift: true, ..COMMAND })),
                        line(),
                        supplied(MacosCatalogItem::Cut, words("Cut"), command('x')),
                        supplied(MacosCatalogItem::Copy, words("Copy"), command('c')),
                        supplied(MacosCatalogItem::Paste, words("Paste"), command('v')),
                        chosen(HerbariumAction::Discard),
                        supplied(MacosCatalogItem::SelectAll, words("Select All"), command('a')),
                        line(),
                        chosen(HerbariumAction::Find),
                    ],
                    because: rule("macos.menu.skeleton", MENU_BAR),
                },
                MacosMenuPlan {
                    role: MacosMenuRole::Ordinary,
                    title: words("View"),
                    items: list![
                        chosen(HerbariumAction::ShowDetails),
                        line(),
                        supplied(
                            MacosCatalogItem::ToggleInspector,
                            words("Show Inspector"),
                            Some(MacosKeyEquivalent { key: 'i', option: true, ..COMMAND })
                        ),
                        line(),
                        supplied(
                            MacosCatalogItem::ToggleToolbar,
                            words("Show Toolbar"),
                            Some(MacosKeyEquivalent { key: 't', option: true, ..COMMAND })
                        ),
                        supplied(MacosCatalogItem::CustomizeToolbar, words("Customize Toolbar").with_ellipsis(), None),
                        line(),
                        supplied(
                            MacosCatalogItem::ToggleFullScreen,
                            words("Enter Full Screen"),
                            Some(MacosKeyEquivalent { key: 'f', control: true, ..COMMAND })
                        ),
                    ],
                    because: rule("macos.menu.skeleton", MENU_BAR),
                },
                MacosMenuPlan {
                    role: MacosMenuRole::Ordinary,
                    title: title("herbarium"),
                    items: list![
                        chosen(HerbariumAction::AddSpecimens),
                        chosen(HerbariumAction::Unlock),
                        line(),
                        MacosMenuItemPlan {
                            item: MacosMenuItem::Submenu(MacosMenuPlan {
                                role: MacosMenuRole::Ordinary,
                                title: title("specimen"),
                                items: list![
                                    chosen(HerbariumAction::ViewSpecimen),
                                    chosen(HerbariumAction::ExportTo),
                                    chosen(HerbariumAction::ExportHere),
                                ],
                                because: rule("macos.menu.app-specific-by-noun", MENU_BAR),
                            }),
                            made_by: MacosMenuItemMaker::Realiser,
                            because: rule("macos.menu.app-specific-by-noun", MENU_BAR),
                        },
                    ],
                    because: rule("macos.menu.app-specific-by-noun", MENU_BAR),
                },
                MacosMenuPlan {
                    role: MacosMenuRole::Windows,
                    title: words("Window"),
                    items: list![
                        supplied(MacosCatalogItem::Minimize, words("Minimize"), command('m')),
                        supplied(MacosCatalogItem::Zoom, words("Zoom"), None),
                        line(),
                        supplied(MacosCatalogItem::BringAllToFront, words("Bring All to Front"), None),
                    ],
                    because: rule("macos.menu.skeleton", MENU_BAR),
                },
                MacosMenuPlan {
                    role: MacosMenuRole::Help,
                    title: words("Help"),
                    items: list![supplied(MacosCatalogItem::ShowHelp, words("Herbarium Help"), command('?'))],
                    because: rule("macos.menu.skeleton", MENU_BAR),
                },
            ],
            because: rule("macos.menu.skeleton", MENU_BAR),
        },
        windows: list![
            MacosWindowPlan {
                scene: SCENE_BROWSER,
                kind: MacosWindowKind::Document,
                default_width: 860,
                default_height: 540,
                toolbar: Some(MacosToolbarPlan {
                    identifier: text!("browser"),
                    default_items: list![
                        MacosToolbarItemIdentifier::Own(text!("add-specimens")),
                        MacosToolbarItemIdentifier::Own(text!("export-to")),
                        MacosToolbarItemIdentifier::FlexibleSpace,
                        MacosToolbarItemIdentifier::Own(text!("find")),
                        MacosToolbarItemIdentifier::ToggleInspector,
                    ],
                    allowed_items: list![
                        MacosToolbarItemPlan {
                            identifier: MacosToolbarItemIdentifier::Own(text!("add-specimens")),
                            control: MacosToolbarControl::Button(HerbariumAction::AddSpecimens.id()),
                            label: words("Add"),
                            symbol: Some(MacosSymbolName(text!("plus"))),
                            visibility_priority: MacosVisibilityPriority::High,
                            shown_when: MacosPlanCondition::Always,
                            because: rule("macos.toolbar.in-view", TOOLBARS),
                        },
                        MacosToolbarItemPlan {
                            identifier: MacosToolbarItemIdentifier::Own(text!("export-to")),
                            control: MacosToolbarControl::Button(HerbariumAction::ExportTo.id()),
                            label: title("export-to"),
                            symbol: Some(MacosSymbolName(text!("square.and.arrow.up"))),
                            visibility_priority: MacosVisibilityPriority::Standard,
                            shown_when: MacosPlanCondition::Always,
                            because: rule("macos.toolbar.if-room", TOOLBARS),
                        },
                        MacosToolbarItemPlan {
                            identifier: MacosToolbarItemIdentifier::Own(text!("find")),
                            control: MacosToolbarControl::SearchField(PART_FILTER),
                            label: words("Search"),
                            symbol: None,
                            visibility_priority: MacosVisibilityPriority::Standard,
                            shown_when: MacosPlanCondition::Always,
                            because: rule("macos.toolbar.search-at-trailing-edge", TOOLBARS),
                        },
                    ],
                    user_can_customize: true,
                    style: MacosToolbarStyle::Unified,
                    because: rule("macos.toolbar.browser", TOOLBARS),
                }),
                parts: list![
                    MacosPartPlan {
                        part: PART_SPECIMENS,
                        realised_as: MacosPartRealisation::Table(MacosTablePlan {
                            collection: SPECIMENS,
                            shows: MacosCollectionExtent::Outline,
                            empty: MacosTableWithoutRowsPlan {
                                document_is_empty: PlanTold::NotTold(rule("macos.collection.says-nothing-if-empty", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                                folder_is_empty: PlanTold::NotTold(rule("macos.collection.says-nothing-if-empty", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                                not_all_was_read: PlanTold::NotTold(rule("macos.collection.leaves-an-unread-rest-to-its-notice", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                            },
                            sort_offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
                            column_memory: Some(PlannedColumnMemory {
                                remembered_as: text!("specimens"),
                                widths: PlannedWidthMemory::Kept,
                                reset: words("Reset Columns"),
                                because: rule("macos.collection.columns-remembered", "docs/decisions/0056-columns-by-keys-and-remembered.md"),
                            }),
                            columns: list![
                                column(COLUMN_NAME, "name", 320, true, true),
                                column(COLUMN_SCAN_SIZE, "scan-size", 90, false, true),
                                column(COLUMN_COLLECTED, "collected", 150, false, true),
                                column(COLUMN_KIND, "kind", 120, false, false),
                            ],
                            activation: HerbariumAction::ViewSpecimen.id(),
                            context_menu: list![
                                chosen(HerbariumAction::ViewSpecimen),
                                chosen(HerbariumAction::ExportTo),
                                chosen(HerbariumAction::ExportHere),
                                line(),
                                chosen(HerbariumAction::Discard),
                            ],
                        }),
                        because: rule("macos.part.collection", CHECKLIST),
                    },
                    MacosPartPlan {
                        part: PART_LOCATION,
                        realised_as: MacosPartRealisation::NotRealisedHere,
                        because: rule("macos.part.location-in-outline", CHECKLIST),
                    },
                    MacosPartPlan {
                        part: PART_FILTER,
                        realised_as: MacosPartRealisation::ToolbarSearchField {
                            ignoring_case: true,
                            partly_shown: Some(MacosPartlyShownPlan {
                                stands_for: MacosFolderOnTheWay::IsWhatIsShownOfIt,
                                column: None,
                                text: platform_says("{files} of {total} files"),
                                because: rule("macos.filter.folder-on-the-way-is-what-is-shown", CHECKLIST),
                            }),
                            nothing_found: MacosNothingFoundPlan {
                                symbol: MacosSymbolName(text!("magnifyingglass")),
                                heading: words("No Results"),
                                explanation: platform_says("Try a new search."),
                                because: rule("macos.filter.page-if-nothing-found", CHECKLIST),
                            },
                            nothing_found_in_what_was_read: PlanTold::Told(MacosNothingFoundPlan {
                                symbol: MacosSymbolName(text!("magnifyingglass")),
                                heading: words("No Results"),
                                explanation: platform_says("Try a new search."),
                                because: rule("macos.filter.says-so-though-not-all-was-read", CHECKLIST),
                            }),
                        },
                        because: rule("macos.part.filter", TOOLBARS),
                    },
                    MacosPartPlan {
                        part: PART_DETAILS,
                        realised_as: MacosPartRealisation::Inspector { shown_at_first: false, several_selected: Some(words("{count} Items")) },
                        because: rule("macos.part.detail-in-browser", CHECKLIST),
                    },
                    MacosPartPlan {
                        part: PART_NOTHING_OPEN,
                        realised_as: MacosPartRealisation::Placeholder(MacosPlaceholderPlan {
                            shown_when: PlanPlaceholderCondition::NoDocument,
                            symbol: MacosSymbolName(text!("shippingbox")),
                            heading: title("nothing-open"),
                            explanation: Some(told("nothing-open", true)),
                            button: Some(HerbariumAction::Open.id()),
                        }),
                        because: rule("macos.part.placeholder", CHECKLIST),
                    },
                    MacosPartPlan {
                        part: PART_UNREADABLE,
                        realised_as: MacosPartRealisation::Unreadable(MacosUnreadablePlan {
                            heading: title("herbarium-unreadable"),
                            close: words("OK"),
                            way_past: None,
                            sheet_prevents_termination: false,
                            incomplete: title("herbarium-incomplete"),
                        }),
                        because: rule("macos.part.unreadable", ALERTS),
                    },
                    MacosPartPlan {
                        part: PART_IN_DOUBT,
                        realised_as: MacosPartRealisation::InDoubt(MacosInDoubtPlan {
                            described_in_more_than_one_way: told("herbarium-in-doubt", true),
                            opened_though_damaged: told("herbarium-though-damaged", true),
                        }),
                        because: rule("macos.part.in-doubt", CHECKLIST),
                    },
                    MacosPartPlan {
                        part: PART_LOCKED,
                        realised_as: MacosPartRealisation::Notice(MacosNoticePlan {
                            shown_when: LOCKED.id(),
                            message: told("herbarium-is-locked", true),
                            button: Some(HerbariumAction::Unlock.id()),
                        }),
                        because: rule("macos.part.notice", CHECKLIST),
                    },
                    MacosPartPlan {
                        part: PART_PRESSED_FLOWER,
                        realised_as: MacosPartRealisation::HandWritten,
                        because: Because::Authored { reason: "draws the selected specimen's scan" },
                    },
                ],
                housing: Some(MacosWindowHousingPlan { housing: MacosHousing::OneDocument { tabbing: MacosWindowTabbing::Automatic }, because: rule("macos.window.tabbing-is-the-users", "docs/decisions/0021-windows-tabs-documents.md section 2") }),
                because: rule("macos.window.browser", CHECKLIST),
            },
            MacosWindowPlan {
                scene: SCENE_PROPERTIES,
                kind: MacosWindowKind::Auxiliary { title: words("{document} Info") },
                default_width: 320,
                default_height: 420,
                toolbar: None,
                parts: list![MacosPartPlan {
                    part: PART_PROPERTIES,
                    realised_as: MacosPartRealisation::FactGrid,
                    because: rule("macos.part.detail-in-fact-sheet", CHECKLIST),
                }],
                housing: None,
                because: rule("macos.window.fact-sheet", CHECKLIST),
            },
        ],
        empty_start: MacosEmptyStartPlan {
            shows: MacosEmptyStart::Window(SCENE_BROWSER),
            because: rule("macos.start.browser-with-placeholder", "docs/decisions/0018-plan-type-gaps.md"),
        },
        gathering: list![
            MacosGatheringPlan {
                action: HerbariumAction::Open.id(),
                panel: MacosGatheringPanel::OpenPanel {
                    param: PARAM_FILE,
                    chooses_folder: false,
                    allows_multiple: false,
                    allows: MacosAllowedContent::Documents(list![HERBARIUM]),
                    message: None,
                    prompt: words("Open"),
                    accessory_rows: list![],
                },
                presented: MacosPresentation::ApplicationModal,
                because: rule("macos.gather.files", CHECKLIST),
            },
            MacosGatheringPlan {
                action: HerbariumAction::AddSpecimens.id(),
                panel: MacosGatheringPanel::OpenPanel {
                    param: PARAM_SOURCES,
                    chooses_folder: false,
                    allows_multiple: true,
                    allows: MacosAllowedContent::Anything,
                    message: None,
                    prompt: words("Add"),
                    accessory_rows: list![],
                },
                presented: MacosPresentation::Sheet,
                because: rule("macos.gather.files", CHECKLIST),
            },
            MacosGatheringPlan {
                action: HerbariumAction::ExportTo.id(),
                panel: MacosGatheringPanel::OpenPanel {
                    param: PARAM_DESTINATION,
                    chooses_folder: true,
                    allows_multiple: false,
                    allows: MacosAllowedContent::Anything,
                    message: Some(title("export-to")),
                    prompt: words("Export"),
                    accessory_rows: list![],
                },
                presented: MacosPresentation::Sheet,
                because: rule("macos.gather.files", CHECKLIST),
            },
            MacosGatheringPlan {
                action: HerbariumAction::Unlock.id(),
                panel: MacosGatheringPanel::Form {
                    heading: title("unlock"),
                    rows: list![MacosFormRow {
                        param: PARAM_PASSWORD,
                        label: title("password"),
                        control: MacosFormControl::SecureTextField,
                    }],
                    accept_label: title("unlock"),
                    cancel_label: words("Cancel"),
                },
                presented: MacosPresentation::Sheet,
                because: rule("macos.gather.form", CHECKLIST),
            },
        ],
        consequences: list![MacosConsequencePlan {
            action: HerbariumAction::Discard.id(),
            before: MacosBeforeConsequence::Ask(MacosAlertPlan {
                critical: false,
                message_text: words("Delete the selected specimens?"),
                informative_text: Some(platform_says("You can’t undo this action.")),
                buttons: list![
                    MacosAlertButton {
                        answer: MacosAlertAnswer::Proceed,
                        label: words("Delete"),
                        // Chosen deliberately, from a menu item that says "Delete…".
                        is_destructive: false,
                        key: MacosAlertKey::None,
                    },
                    MacosAlertButton {
                        answer: MacosAlertAnswer::Dismiss,
                        label: words("Cancel"),
                        is_destructive: false,
                        key: MacosAlertKey::Escape,
                    },
                ],
                presented: MacosPresentation::Sheet,
            }),
            because: rule("macos.consequence.ask-if-irreversible", ALERTS),
        }],
        questions: list![MacosQuestionPlan {
            question: HerbariumQuestion::UnknownSpecies.id(),
            alert: MacosAlertPlan {
                critical: false,
                message_text: sentence("keep-unknown-species"),
                informative_text: Some(told("unknown-species", true)),
                buttons: list![
                    MacosAlertButton {
                        answer: MacosAlertAnswer::Choose(HerbariumChoice::KeepAsUnknown.id()),
                        label: title("keep-as-unknown"),
                        is_destructive: false,
                        key: MacosAlertKey::Return,
                    },
                    MacosAlertButton {
                        answer: MacosAlertAnswer::Choose(HerbariumChoice::DropSpecimens.id()),
                        label: title("drop-specimens"),
                        is_destructive: true,
                        key: MacosAlertKey::None,
                    },
                    MacosAlertButton {
                        answer: MacosAlertAnswer::Choose(HerbariumChoice::CancelAdding.id()),
                        label: title("cancel-adding"),
                        is_destructive: false,
                        key: MacosAlertKey::Escape,
                    },
                ],
                presented: MacosPresentation::Sheet,
            },
            because: rule("macos.question.button-roles", ALERTS),
        }],
        jobs: list![
            job(HerbariumOperation::Open, "opening", None),
            job(HerbariumOperation::AddSpecimens, "updating", Some(title("add-anyway"))),
            job(HerbariumOperation::Export, "exporting", Some(title("export-anyway"))),
            job(HerbariumOperation::Discard, "discarding", None),
        ],
        job_presentation: MacosJobPresentationPlan {
            one: words("{activity} “{worked_on}”"),
            waiting: words("Waiting for an answer"),
            ended: MacosJobEndingWords {
                completed: words("{activity} “{worked_on}” Has Finished"),
                left_out_one: platform_says("One item was left out."),
                left_out_many: platform_says("{count} items were left out."),
                left_incomplete_one: platform_says("One unfinished file could not be removed."),
                left_incomplete_many: platform_says("{count} unfinished files could not be removed."),
                called_otherwise_one: platform_says("One item has another name here."),
                called_otherwise_many: platform_says("{count} items have another name here."),
                kept_as_chosen_one: platform_says("One item that was there already was kept."),
                kept_as_chosen_many: platform_says("{count} items that were there already were kept."),
                in_place_one: platform_says("One item was finished before this stopped, and was not removed."),
                in_place_many: platform_says("{count} items were finished before this stopped, and were not removed."),
                in_place_some: platform_says("Some items were finished before this stopped, and were not removed."),
                in_place_perhaps: platform_says("Some items may have been finished before this stopped."),
                cancelled: words("{activity} “{worked_on}” Was Cancelled"),
                failed: words("{activity} “{worked_on}” Has Failed"),
            },
            row: MacosJobRowPlan {
                line: PlanJobLineOrder { steps: list![
                    step(JobCircumstance::CleaningUp, PlanJobLineAnswer::Told, rule("macos.job.says-first-that-it-cleans-up", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::ToldToStop, PlanJobLineAnswer::Told, rule("macos.job.says-that-it-was-told-to-stop", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::AsksSomething, PlanJobLineAnswer::Told, rule("macos.job.says-that-it-waits-for-an-answer", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::Queued, PlanJobLineAnswer::Told, rule("macos.job.says-why-it-has-not-begun", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::MakesFolders, PlanJobLineAnswer::Told, rule("macos.job.counts-folders-while-making-them", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::HasAmounts, PlanJobLineAnswer::Told, rule("macos.job.says-how-much-is-done", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::StandsStill, PlanJobLineAnswer::PassedOver, rule("macos.job.keeps-its-amounts-while-paused", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::Stalled, PlanJobLineAnswer::PassedOver, rule("macos.job.does-not-say-that-it-is-stalled", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                ] },
                queued: MacosJobQueuedWords {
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
                cancel_symbol: MacosSymbolName(text!("xmark.circle.fill")),
                cancel: words("Cancel"),
                answer: words("Answer").with_ellipsis(),
                details: words("Details").with_ellipsis(),
                close_symbol: MacosSymbolName(text!("xmark")),
                close: words("Close"),
                because: rule("macos.job.row", CHECKLIST),
            },
            report: MacosJobReportPlan {
                heading: words("Not everything in “{worked_on}” is as you asked."),
                width: 480,
                height: 360,
                now_called: platform_says("It is now “{name}”."),
                not_named_one: platform_says("One more is not named here."),
                not_named_many: platform_says("{count} more are not named here."),
                close: words("Close"),
                because: rule("macos.job.report-in-a-sheet", REMARKS),
            },
            leftover: MacosLeftoverRowPlan {
                heading: words("Unfinished Files Left Behind"),
                will_try_again: platform_says("The app will try again when it next starts."),
                folder_not_there: platform_says("Look for the disk that these folders are on."),
                given_up: platform_says("If these folders come back, remove what is in them yourself."),
                show_in_finder: words("Show in Finder"),
                because: rule("macos.job.leftovers-among-the-jobs", REMARKS),
            },
            progress_window: MacosProgressWindowPlan { title: words("Activity"), width: 400, because: rule("macos.job.progress-window", OUTLIVING) },
            notification: MacosJobNotificationPlan { because: rule("macos.job.notification", CHECKLIST) },
            because: rule("macos.job.says-what-and-of-what", OUTLIVING),
        },
        job_questions: MacosJobQuestionsPlan {
            name_taken: MacosNameTakenPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: words("Replace “{name}”?"),
                    informative_text: Some(platform_says("Something with this name is there already.")),
                    buttons: list![
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::Replace), "Replace", true, MacosAlertKey::None),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::KeepBoth), "Keep Both", false, MacosAlertKey::None),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::Skip), "Skip", false, MacosAlertKey::None),
                    ],
                    presented: MacosPresentation::Sheet,
                },
                about: words("{activity} “{worked_on}”"),
                left: MacosJobQuestionLeft::SetsAside,
                existing: words("Already There"),
                incoming: words("New"),
                size: words("Size: {size}"),
                modified: words("Modified: {modified}"),
                for_all: words("Apply to all"),
                because: rule("macos.job.asks-before-replacing", ALERTS),
            },
            name_taken_by_a_folder: MacosNameTakenByAFolderPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: words("A folder named “{name}” is already in “{destination}”."),
                    informative_text: Some(platform_says("It stays as it is.")),
                    buttons: list![
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::KeepBoth), "Keep Both", false, MacosAlertKey::None),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::Skip), "Skip", false, MacosAlertKey::None),
                    ],
                    presented: MacosPresentation::Sheet,
                },
                because: rule("macos.job.never-replaces-a-folder", ALERTS),
            },
            password: MacosJobPasswordPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: words("“{locked}” is locked."),
                    informative_text: None,
                    buttons: list![
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::Unlock), "Unlock", false, MacosAlertKey::Return),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::KeepLocked), "Keep Locked", false, MacosAlertKey::Escape),
                    ],
                    presented: MacosPresentation::Sheet,
                },
                left: MacosJobQuestionLeft::PressesItsButton,
                after_a_wrong_one: platform_says("That password was not right."),
                field: words("Password"),
                because: rule("macos.job.asks-for-password", ALERTS),
            },
            entry_failed: MacosEntryFailedPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: words("There is a problem with “{item}”."),
                    informative_text: None,
                    buttons: list![
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::TryAgain), "Try Again", false, MacosAlertKey::None),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::Skip), "Skip", false, MacosAlertKey::None),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::StopJob), "Stop", false, MacosAlertKey::None),
                    ],
                    presented: MacosPresentation::Sheet,
                },
                left: MacosJobQuestionLeft::SetsAside,
                for_all: words("Apply to all"),
                because: rule("macos.job.asks-after-a-failure", ALERTS),
            },
            go_ahead: MacosGoAheadPlan {
                alert: MacosAlertPlan {
                    critical: false,
                    message_text: words("Make {folders} folders?"),
                    informative_text: Some(platform_says("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    buttons: list![
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::GoAhead), "{go_on}", false, MacosAlertKey::None),
                        answers(MacosAlertAnswer::AnswerJob(MacosJobAnswer::StopJob), "Cancel", false, MacosAlertKey::Escape),
                    ],
                    presented: MacosPresentation::Sheet,
                },
                about: words("{activity} “{worked_on}”"),
                informative_text_of_one: platform_says("One item from “{worked_on}” makes {folders} folders that it does not list."),
                left: MacosJobQuestionLeft::PressesItsButton,
                so_far: MacosGoAheadWords { message_text: words("Make more than {folders} folders?"), informative_text: platform_says("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."), informative_text_of_one: Some(platform_says("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list.")) },
                lacks_bytes: MacosGoAheadWords { message_text: words("Not enough space"), informative_text: platform_says("This takes {needed}, and “{destination}” has {free} free."), informative_text_of_one: None },
                lacks_files: MacosGoAheadWords { message_text: words("Too many files for the disk"), informative_text: platform_says("This makes {needed} files and folders, and “{destination}” has room for {free} more."), informative_text_of_one: Some(platform_says("This makes one file or folder, and “{destination}” has room for {free} more.")) },
                because: rule("macos.job.asks-before-too-much", "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4"),
            },
            without_window: MacosOwnWindowPlan {
                width: 400,
                arrives: MacosOwnWindowArrival::InFrontWithoutTheKeyboard,
                succession_ms: 1000,
                because: rule("macos.job.question-is-a-window", "docs/decisions/0039-a-question-without-a-window-on-macos.md item 6"),
            },
        },
        quit_with_jobs: MacosQuitQuestionPlan {
            alert: MacosAlertPlan {
                critical: false,
                message_text: words("{app} still has an operation in progress."),
                informative_text: None,
                buttons: list![
                    answers(MacosAlertAnswer::Proceed, "Stop and Quit", true, MacosAlertKey::None),
                    answers(MacosAlertAnswer::Dismiss, "Cancel", false, MacosAlertKey::Escape),
                ],
                presented: MacosPresentation::ApplicationModal,
            },
            about: words("{activity} “{worked_on}”"),
            of_several: words("{app} is still working on {count} things."),
            because: rule("macos.quit.asks-while-jobs-run", OUTLIVING),
        },
        refusals: MacosRefusalsPlan {
            one: words("{activity} “{worked_on}” Has Failed"),
            same_operation: words("{activity} Has Failed"),
            settings_not_saved: words("Settings Not Saved"),
            other: words("This Was Not Done"),
            line: words("“{name}”: {message}"),
            lines: 3,
            more: platform_says("And {count} more."),
            mistake: platform_says("That is a mistake in this app. Its log says more."),
            close: words("OK"),
            sheet_prevents_termination: false,
            without_window: MacosOwnWindowPlan {
                width: 400,
                arrives: MacosOwnWindowArrival::WithTheKeyboard,
                succession_ms: 0,
                because: rule("macos.refusal.is-a-window", "docs/decisions/0039-a-question-without-a-window-on-macos.md item 6"),
            },
            because: rule("macos.refusal.alert", "docs/decisions/0030-refusals-nobody-waits-for.md item 4"),
        },
        setting_defaults: list![
            SettingDefaultPlan { setting: SETTING_RESOLUTION.id(), value: ParamConstant::Number(300), because: rule("macos.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_WITH_NOTES.id(), value: ParamConstant::Flag(false), because: rule("macos.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CONTENT, value: ParamConstant::Choice(HerbariumChoice::Scans.id()), because: rule("macos.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_FOLDER, value: ParamConstant::NoDirectoryChosen, because: rule("macos.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CAPTION, value: ParamConstant::Text(""), because: rule("macos.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_TRUSTED_SOURCES, value: ParamConstant::Text(""), because: rule("macos.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
        ],
        settings: Some(MacosSettingsPlan {
            taken: MacosSettingsTaken::AtOnce,
            title_of_one_pane: words("Herbarium Settings"),
            width: 520,
            panes: list![MacosSettingsPanePlan {
                page: PAGE_EXPORT,
                title: title("exporting"),
                symbol: MacosSymbolName(text!("tray.and.arrow.up")),
                groups: list![
                    MacosSettingsGroupPlan {
                        title: Some(sentence("scans")),
                        rows: list![
                            setting(SETTING_RESOLUTION.id(), "resolution", MacosSettingControl::Stepper),
                            setting(SETTING_WITH_NOTES.id(), "with-notes", MacosSettingControl::Checkbox),
                        ],
                    },
                    MacosSettingsGroupPlan {
                        title: None,
                        rows: list![
                            setting(SETTING_CONTENT, "content", MacosSettingControl::RadioButtons {
                                choices: list![
                                    MacosSettingChoicePlan { choice: HerbariumChoice::Scans.id(), label: sentence("scans") },
                                    MacosSettingChoicePlan { choice: HerbariumChoice::LabelsOnly.id(), label: sentence("labels-only") },
                                ],
                            }),
                            setting(SETTING_FOLDER, "destination", MacosSettingControl::Folder { choose: words("Choose").with_ellipsis(), none: words("None") }),
                            setting(SETTING_CAPTION, "label", MacosSettingControl::TextField),
                        ],
                    },
                ],
            }],
            locked: platform_says("A profile has set this."),
            no_storage: platform_says("Settings can’t be changed now."),
            because: rule("macos.settings.window-of-panes", CHECKLIST),
        }),
        row_in_doubt: MacosRowInDoubtPlan {
            symbol: MacosSymbolName(text!("exclamationmark.triangle.fill")),
            description: platform_says("This item is described in two different ways."),
            because: rule("macos.collection.emblem-if-in-doubt", CHECKLIST),
        },
        spelled_name: MacosSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: rule("macos.collection.spells-out-what-is-hidden", "docs/decisions/0071-a-name-that-cannot-be-seen.md"),
        },
        automation: MacosAutomationPlan {
            dictionary: MacosScriptingDictionary {
                suite_name: text!("Herbarium Suite"),
                suite_code: FourCharCode(*b"Herb"),
                commands: list![
                    verb(HerbariumOperation::Open, "open herbarium", b"Open"),
                    verb(HerbariumOperation::AddSpecimens, "add specimens", b"AddS"),
                    verb(HerbariumOperation::Export, "export", b"Expt"),
                    verb(HerbariumOperation::Discard, "discard", b"Disc"),
                    verb(HerbariumOperation::Unlock, "unlock", b"Unlk"),
                ],
                classes: list![
                    MacosScriptClassPlan {
                        represents: AutomationSubject::Application,
                        name: text!("application"),
                        code: FourCharCode(*b"capp"),
                        cocoa_class: None,
                        properties: list![MacosScriptPropertyPlan {
                            name: text!("trusted sources"),
                            code: FourCharCode(*b"HeTr"),
                            reads: AutomationPropertySource::Setting(SETTING_TRUSTED_SOURCES),
                            writable: true,
                        }],
                        elements: list![AutomationSubject::Document(HERBARIUM)],
                        because: rule("macos.scripting.class-per-subject", SCRIPTING),
                    },
                    MacosScriptClassPlan {
                        represents: AutomationSubject::Document(HERBARIUM),
                        name: text!("herbarium"),
                        code: FourCharCode(*b"HeDo"),
                        cocoa_class: Some(text!("DiogenesMacosScriptDocument")),
                        properties: list![
                            MacosScriptPropertyPlan {
                                name: text!("locked"),
                                code: FourCharCode(*b"HeLk"),
                                reads: AutomationPropertySource::Observable(LOCKED.id()),
                                writable: false,
                            },
                            MacosScriptPropertyPlan {
                                name: text!("curator"),
                                code: FourCharCode(*b"HeCu"),
                                reads: AutomationPropertySource::Fact { sheet: HERBARIUM_FACTS, fact: FACT_CURATOR },
                                writable: false,
                            },
                        ],
                        elements: list![AutomationSubject::Item(SPECIMENS)],
                        because: rule("macos.scripting.class-per-subject", SCRIPTING),
                    },
                    MacosScriptClassPlan {
                        represents: AutomationSubject::Item(SPECIMENS),
                        name: text!("specimen"),
                        code: FourCharCode(*b"HeSp"),
                        cocoa_class: Some(text!("DiogenesMacosScriptEntry")),
                        properties: list![MacosScriptPropertyPlan {
                            name: text!("scan size"),
                            code: FourCharCode(*b"HeSz"),
                            reads: AutomationPropertySource::Column(COLUMN_SCAN_SIZE),
                            writable: false,
                        }],
                        elements: list![],
                        because: rule("macos.scripting.class-per-subject", SCRIPTING),
                    },
                ],
                because: rule("macos.scripting.one-suite", SCRIPTING),
            },
            app_intents: list![
                MacosAppIntentPlan {
                    operation: HerbariumOperation::AddSpecimens.id(),
                    type_name: text!("AddSpecimensIntent"),
                    title: title("add-specimens"),
                    because: rule("macos.intents.marked-operations", "docs/decisions/0006-macos-frontend.md D6"),
                },
                MacosAppIntentPlan {
                    operation: HerbariumOperation::Export.id(),
                    type_name: text!("ExportIntent"),
                    title: words("Export Specimens"),
                    because: rule("macos.intents.marked-operations", "docs/decisions/0006-macos-frontend.md D6"),
                },
            ],
        },
        document_types: list![MacosDocumentTypePlan {
            kind: HERBARIUM,
            uniform_type_identifier: text!("org.example.herbarium"),
            role: MacosDocumentTypeRole::Editor,
            document_class: text!("DiogenesMacosDocument"),
            because: rule("macos.document-type.editor-if-writable", "docs/decisions/0006-macos-frontend.md D4"),
        }],
        runtime_classes: list![
            MacosRuntimeClassPlan { name: text!("DiogenesMacosDocument"), looked_up_by: MacosClassLookup::InfoPlist },
            MacosRuntimeClassPlan { name: text!("DiogenesMacosDocumentController"), looked_up_by: MacosClassLookup::Nobody },
            MacosRuntimeClassPlan { name: text!("DiogenesMacosDocumentWindowController"), looked_up_by: MacosClassLookup::Nobody },
            MacosRuntimeClassPlan { name: text!("DiogenesMacosScriptDocument"), looked_up_by: MacosClassLookup::ScriptingDefinition },
            MacosRuntimeClassPlan { name: text!("DiogenesMacosScriptEntry"), looked_up_by: MacosClassLookup::ScriptingDefinition },
            MacosRuntimeClassPlan { name: text!("DiogenesMacosScriptCommand"), looked_up_by: MacosClassLookup::ScriptingDefinition },
        ],
    }
}
