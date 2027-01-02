// The herbarium on Windows. See `mod.rs`.
{
    use diogenes_plan::windows::*;

    const COMMAND_BAR: &str = "https://learn.microsoft.com/windows/apps/develop/ui/controls/command-bar";
    const FLYOUT: &str = "https://learn.microsoft.com/windows/apps/develop/ui/controls/command-bar-flyout";
    const IDIOMS: &str = "docs/research/windows.md §1.2";
    const FRONTEND: &str = "docs/decisions/0005-windows-frontend.md D5";

    const REMARKS: &str = "docs/decisions/0033-finished-with-remarks.md section 5";
    const SETTINGS: &str = "https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings";
    const SECONDARY: WindowsPlacement = WindowsPlacement::CommandBarSecondary;
    const FLYOUT_LIST: WindowsPlacement = WindowsPlacement::ContextFlyoutSecondary;

    const PROGRESS: &str = "https://learn.microsoft.com/windows/win32/uxguide/win-dialog-box#progress-dialogs";

    helper! {
        fn answers(answer: WindowsJobAnswer, label: &'static str, access_key: char, is_default: bool, is_cancel: bool) -> WindowsPromptButton {
            WindowsPromptButton { answer: WindowsPromptAnswer::AnswerJob(answer), label: words(label).with_access_key(access_key), is_default, is_cancel }
        }
    }
    helper! {
        fn with_control(key: char, yields_to_text_input: bool) -> Option<WindowsAccelerator> {
            Some(WindowsAccelerator {
                chord: WindowsKeyChord { control: true, shift: false, alt: false, key: WindowsVirtualKey::character(key) },
                yields_to_text_input,
            })
        }
    }
    helper! {
        fn placed(
            action: HerbariumAction,
            placements: Cow<'static, [WindowsPlacement]>,
            access_key: Option<WindowsAccessKey>,
            accelerator: Option<WindowsAccelerator>,
        ) -> WindowsPlacedAction {
            WindowsPlacedAction {
                action: action.id(),
                placements,
                access_key,
                accelerator,
                because: rule("windows.placement.by-prominence", COMMAND_BAR),
            }
        }
    }
    helper! {
        fn action(placed: WindowsPlacedAction, label: PlanLabel, glyph: Option<WindowsGlyph>, effect: WindowsActionEffect) -> WindowsActionPlan {
            WindowsActionPlan {
                placed,
                label,
                glyph,
                effect,
                because: rule("windows.action.role-else-named", IDIOMS),
            }
        }
    }
    helper! {
        fn item(action: HerbariumAction, access_key: char) -> WindowsClassicMenuItem {
            WindowsClassicMenuItem::Action { action: action.id(), access_key: Some(WindowsAccessKey(access_key)) }
        }
    }
    helper! {
        fn column(column: ColumnId, key: &'static str, width: u32, shows_icon: bool, initially_visible: bool) -> WindowsColumnPlan {
            WindowsColumnPlan {
                column,
                title: sentence(key),
                width,
                shows_icon,
                initially_visible,
                because: rule("windows.column.by-value-type", IDIOMS),
            }
        }
    }
    helper! {
        fn setting(setting: SettingId, key: &'static str, access_key: char, control: WindowsSettingControl) -> WindowsSettingRowPlan {
            WindowsSettingRowPlan {
                setting,
                control,
                header: sentence(key).with_access_key(access_key),
                description: None,
                because: rule("windows.settings.control-by-type", SETTINGS),
            }
        }
    }
    helper! {
        fn job(operation: HerbariumOperation, activity: &'static str, go_on: Option<PlanLabel>) -> WindowsJobPlan {
            WindowsJobPlan {
                operation: operation.id(),
                activity: sentence(activity),
                go_on,
                with_frame: list![WindowsJobSurface::StatusBand, WindowsJobSurface::TaskbarProgress],
                without_frame: list![WindowsJobSurface::ProgressFrame, WindowsJobSurface::AppNotification],
                because: rule("windows.job.status-else-progress-frame", "docs/decisions/0005-windows-frontend.md D6.6"),
            }
        }
    }

    WindowsPlan {
        actions: list![
            action(
                placed(
                    HerbariumAction::Open,
                    list![WindowsPlacement::CommandBarPrimary {
                        label: WindowsLabelPosition::Default,
                        dynamic_overflow_order: Some(3),
                    }],
                    Some(WindowsAccessKey('O')),
                    with_control('o', false)
                ),
                words("Open"),
                Some(WindowsGlyph('\u{E8E5}')),
                WindowsActionEffect::StoreOnly
            ),
            action(
                placed(HerbariumAction::OpenRecent, list![SECONDARY], None, None),
                words("Open recent"),
                None,
                WindowsActionEffect::OfferRecentDocuments
            ),
            action(
                placed(
                    HerbariumAction::Close,
                    list![WindowsPlacement::AcceleratorOnly],
                    None,
                    with_control('w', false)
                ),
                words("Close"),
                None,
                WindowsActionEffect::CloseFrame
            ),
            action(
                placed(HerbariumAction::Quit, list![WindowsPlacement::AcceleratorOnly], None, with_control('q', false)),
                words("Exit"),
                None,
                WindowsActionEffect::Quit
            ),
            action(placed(HerbariumAction::About, list![SECONDARY], None, None), words("About Herbarium"), None, WindowsActionEffect::ShowAbout),
            action(
                placed(HerbariumAction::Preferences, list![SECONDARY], None, None),
                words("Settings"),
                Some(WindowsGlyph('\u{E713}')),
                WindowsActionEffect::ShowSettings
            ),
            action(
                placed(
                    HerbariumAction::AddSpecimens,
                    list![WindowsPlacement::CommandBarPrimary {
                        label: WindowsLabelPosition::Default,
                        dynamic_overflow_order: Some(2),
                    }],
                    Some(WindowsAccessKey('A')),
                    Some(WindowsAccelerator {
                        chord: WindowsKeyChord { control: true, shift: true, alt: false, key: WindowsVirtualKey::character('a') },
                        yields_to_text_input: false,
                    })
                ),
                sentence("add-specimens"),
                Some(WindowsGlyph('\u{E710}')),
                WindowsActionEffect::StoreOnly
            ),
            action(
                placed(
                    HerbariumAction::ExportTo,
                    list![
                        WindowsPlacement::CommandBarPrimary {
                            label: WindowsLabelPosition::Collapsed,
                            dynamic_overflow_order: Some(1),
                        },
                        FLYOUT_LIST,
                    ],
                    Some(WindowsAccessKey('X')),
                    None
                ),
                sentence("export-to"),
                Some(WindowsGlyph('\u{EDE1}')),
                WindowsActionEffect::StoreOnly
            ),
            action(placed(HerbariumAction::ExportHere, list![FLYOUT_LIST], None, None), sentence("export-here"), None, WindowsActionEffect::StoreOnly),
            action(
                placed(HerbariumAction::ViewSpecimen, list![FLYOUT_LIST], None, None),
                sentence("view-specimen"),
                Some(WindowsGlyph('\u{E890}')),
                WindowsActionEffect::StoreOnly
            ),
            action(
                placed(
                    HerbariumAction::Discard,
                    list![WindowsPlacement::ContextFlyoutPrimary],
                    None,
                    Some(WindowsAccelerator {
                        chord: WindowsKeyChord { control: false, shift: false, alt: false, key: WindowsVirtualKey::DELETE },
                        yields_to_text_input: true,
                    })
                ),
                words("Delete"),
                Some(WindowsGlyph('\u{E74D}')),
                WindowsActionEffect::StoreOnly
            ),
            action(placed(HerbariumAction::Unlock, list![SECONDARY], None, None), sentence("unlock"), Some(WindowsGlyph('\u{E785}')), WindowsActionEffect::StoreOnly),
            action(
                placed(
                    HerbariumAction::Properties,
                    list![SECONDARY],
                    None,
                    Some(WindowsAccelerator {
                        chord: WindowsKeyChord { control: false, shift: false, alt: true, key: WindowsVirtualKey::RETURN },
                        yields_to_text_input: false,
                    })
                ),
                words("Properties"),
                None,
                WindowsActionEffect::ShowFrame(SCENE_PROPERTIES)
            ),
            action(
                placed(HerbariumAction::Find, list![WindowsPlacement::AcceleratorOnly], None, with_control('f', false)),
                words("Find"),
                Some(WindowsGlyph('\u{E721}')),
                WindowsActionEffect::FocusSearchBox(PART_FILTER)
            ),
            action(placed(HerbariumAction::ShowDetails, list![SECONDARY], None, None), sentence("show-details"), None, WindowsActionEffect::StoreOnly),
        ],
        catalog: list![
            WindowsCatalogCommandPlan {
                command: WindowsCatalogCommand::NewWindow,
                label: words("New window"),
                glyph: Some(WindowsGlyph('\u{E78B}')),
                placements: list![SECONDARY],
                access_key: Some(WindowsAccessKey('W')),
                accelerator: with_control('n', false),
                because: rule("windows.catalog.new-window", COMMAND_BAR),
            },
            WindowsCatalogCommandPlan {
                command: WindowsCatalogCommand::ToggleDetailsPane,
                label: words("Details"),
                glyph: Some(WindowsGlyph('\u{E90D}')),
                placements: list![WindowsPlacement::CommandBarPrimary { label: WindowsLabelPosition::Default, dynamic_overflow_order: Some(1) }],
                access_key: Some(WindowsAccessKey('D')),
                accelerator: None,
                because: rule("windows.catalog.shows-the-details-pane", COMMAND_BAR),
            },
            WindowsCatalogCommandPlan {
                command: WindowsCatalogCommand::SortBy(SPECIMENS, COLUMN_SCAN_SIZE),
                label: sentence("scan-size"),
                glyph: None,
                placements: list![WindowsPlacement::CommandBarMenu],
                access_key: Some(WindowsAccessKey('S')),
                accelerator: None,
                because: rule("windows.collection.sort-by-command", COMMAND_BAR),
            },
        ],
        scenes: list![
            WindowsScenePlan {
                scene: SCENE_BROWSER,
                caption: WindowsCaption::DocumentAndApplication,
                default_width: 960,
                default_height: 600,
                frame: WindowsFramePlan {
                    bands: list![
                        WindowsBandPlan::Commands(WindowsCommandBandPlan {
                            labels: WindowsCommandBarLabels::Right,
                            primary: list![
                                WindowsCommandBarItem::Action(HerbariumAction::Open.id()),
                                WindowsCommandBarItem::Separator,
                                WindowsCommandBarItem::Action(HerbariumAction::AddSpecimens.id()),
                                WindowsCommandBarItem::Action(HerbariumAction::ExportTo.id()),
                                WindowsCommandBarItem::Separator,
                                WindowsCommandBarItem::Catalog(WindowsCatalogCommand::ToggleDetailsPane),
                            ],
                            secondary: list![
                                WindowsCommandBarItem::Catalog(WindowsCatalogCommand::NewWindow),
                                WindowsCommandBarItem::Separator,
                                WindowsCommandBarItem::Action(HerbariumAction::OpenRecent.id()),
                                WindowsCommandBarItem::Separator,
                                WindowsCommandBarItem::Action(HerbariumAction::Unlock.id()),
                                WindowsCommandBarItem::Action(HerbariumAction::ShowDetails.id()),
                                WindowsCommandBarItem::Action(HerbariumAction::Properties.id()),
                                WindowsCommandBarItem::Menu(WindowsCommandMenuPlan {
                                    label: words("Sort"),
                                    glyph: None,
                                    access_key: Some(WindowsAccessKey('T')),
                                    dynamic_overflow_order: None,
                                    items: list![WindowsCommandMenuItem::Catalog(WindowsCatalogCommand::SortBy(SPECIMENS, COLUMN_SCAN_SIZE))],
                                    because: rule("windows.collection.sort-by-command", COMMAND_BAR),
                                }),
                                WindowsCommandBarItem::Separator,
                                WindowsCommandBarItem::Action(HerbariumAction::Preferences.id()),
                                WindowsCommandBarItem::Action(HerbariumAction::About.id()),
                            ],
                        }),
                        WindowsBandPlan::Collection(WindowsCollectionBandPlan {
                            part: PART_SPECIMENS,
                            collection: SPECIMENS,
                            shows: WindowsCollectionExtent::OneFolder,
                            columns: list![
                                column(COLUMN_NAME, "name", 340, true, true),
                                column(COLUMN_SCAN_SIZE, "scan-size", 100, false, true),
                                column(COLUMN_COLLECTED, "collected", 150, false, true),
                                column(COLUMN_KIND, "kind", 140, false, false),
                            ],
                            activation: HerbariumAction::ViewSpecimen.id(),
                            context_flyout: Some(WindowsContextFlyoutPlan {
                                primary: list![WindowsCommandBarItem::Action(HerbariumAction::Discard.id())],
                                secondary: list![
                                    WindowsCommandBarItem::Action(HerbariumAction::ViewSpecimen.id()),
                                    WindowsCommandBarItem::Separator,
                                    WindowsCommandBarItem::Action(HerbariumAction::ExportTo.id()),
                                    WindowsCommandBarItem::Action(HerbariumAction::ExportHere.id()),
                                ],
                                because: rule("windows.flyout.selection-actions", FLYOUT),
                            }),
                            sort_offer: PlannedSortOffer::ShownColumnsAndTheOneInForce,
                            column_memory: Some(PlannedColumnMemory {
                                remembered_as: text!("specimen-list-columns"),
                                widths: PlannedWidthMemory::Kept,
                                reset: words("Reset columns"),
                                because: rule("windows.collection.columns-remembered", COMMAND_BAR),
                            }),
                            empty: WindowsListWithoutRowsPlan {
                                document_is_empty: PlanTold::Told(WindowsEmptyListPlan { text: platform_says("This folder is empty."), because: rule("windows.collection.says-that-a-folder-is-empty", IDIOMS) }),
                                folder_is_empty: PlanTold::Told(WindowsEmptyListPlan { text: platform_says("This folder is empty."), because: rule("windows.collection.says-that-a-folder-is-empty", IDIOMS) }),
                                not_all_was_read: PlanTold::NotTold(rule("windows.collection.leaves-an-unread-rest-to-its-notice", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 3")),
                            },
                        }),
                        WindowsBandPlan::Status(WindowsStatusBandPlan {
                            items: WindowsCountWording { one: words("{count} item"), other: words("{count} items") },
                            selected: WindowsCountWording { one: words("{count} item selected"), other: words("{count} items selected") },
                            selected_total: Some(COLUMN_SCAN_SIZE),
                            because: rule("windows.status.counts", "docs/decisions/0018-plan-type-gaps.md"),
                        }),
                    ],
                    classic_menu_bar: list![
                        WindowsClassicMenu {
                            title: words("File").with_access_key('F'),
                            items: list![
                                WindowsClassicMenuItem::Catalog { command: WindowsCatalogCommand::NewWindow, access_key: Some(WindowsAccessKey('W')) },
                                item(HerbariumAction::Open, 'O'),
                                item(HerbariumAction::OpenRecent, 'R'),
                                WindowsClassicMenuItem::Separator,
                                WindowsClassicMenuItem::Submenu {
                                    title: words("Sort"),
                                    access_key: Some(WindowsAccessKey('T')),
                                    items: list![WindowsClassicMenuItem::Catalog { command: WindowsCatalogCommand::SortBy(SPECIMENS, COLUMN_SCAN_SIZE), access_key: Some(WindowsAccessKey('S')) }],
                                },
                                item(HerbariumAction::Preferences, 'S'),
                                WindowsClassicMenuItem::Separator,
                                item(HerbariumAction::Close, 'C'),
                                item(HerbariumAction::Quit, 'X'),
                            ],
                            because: rule("windows.classic-menu.by-group", FRONTEND),
                        },
                        WindowsClassicMenu {
                            title: words("Edit").with_access_key('E'),
                            items: list![item(HerbariumAction::Find, 'F'), item(HerbariumAction::Discard, 'D')],
                            because: rule("windows.classic-menu.by-group", FRONTEND),
                        },
                        WindowsClassicMenu {
                            title: words("View").with_access_key('V'),
                            items: list![item(HerbariumAction::ShowDetails, 'D')],
                            because: rule("windows.classic-menu.by-group", FRONTEND),
                        },
                        WindowsClassicMenu {
                            title: title("herbarium").with_access_key('H'),
                            items: list![
                                item(HerbariumAction::AddSpecimens, 'A'),
                                item(HerbariumAction::Unlock, 'U'),
                                item(HerbariumAction::Properties, 'R'),
                            ],
                            because: rule("windows.classic-menu.by-group", FRONTEND),
                        },
                        WindowsClassicMenu {
                            title: title("specimen").with_access_key('S'),
                            items: list![
                                item(HerbariumAction::ViewSpecimen, 'V'),
                                item(HerbariumAction::ExportTo, 'X'),
                                item(HerbariumAction::ExportHere, 'H'),
                            ],
                            because: rule("windows.classic-menu.by-group", FRONTEND),
                        },
                        WindowsClassicMenu {
                            title: words("Help").with_access_key('L'),
                            items: list![item(HerbariumAction::About, 'A')],
                            because: rule("windows.classic-menu.by-group", FRONTEND),
                        },
                    ],
                    because: rule("windows.frame.browser", "docs/decisions/0005-windows-frontend.md D1"),
                },
                parts: list![
                    WindowsPartPlan {
                        part: PART_SPECIMENS,
                        realised_as: WindowsPartRealisation::CollectionBand,
                        because: rule("windows.part.collection", "docs/decisions/0005-windows-frontend.md D4"),
                    },
                    WindowsPartPlan {
                        part: PART_LOCATION,
                        realised_as: WindowsPartRealisation::BreadcrumbBar,
                        because: rule("windows.part.location", "docs/decisions/0005-windows-frontend.md D1"),
                    },
                    WindowsPartPlan {
                        part: PART_FILTER,
                        realised_as: WindowsPartRealisation::SearchBox {
                            placeholder: words("Search"),
                            ignoring_case: true,
                            nothing_found: WindowsEmptyListPlan { text: platform_says("No items match your search."), because: rule("windows.filter.list-says-if-nothing-found", IDIOMS) },
                            nothing_found_in_what_was_read: PlanTold::Told(WindowsEmptyListPlan { text: platform_says("No items match your search."), because: rule("windows.filter.says-so-though-not-all-was-read", IDIOMS) }),
                        },
                        because: rule("windows.part.filter", IDIOMS),
                    },
                    WindowsPartPlan {
                        part: PART_DETAILS,
                        realised_as: WindowsPartRealisation::DetailsPane { shown_at_first: false, several_selected: Some(words("{count} items selected")), shown_when: WindowsPlanCondition::FrameAtLeast { epx: 800 } },
                        because: rule("windows.part.detail-in-browser", IDIOMS),
                    },
                    WindowsPartPlan {
                        part: PART_NOTHING_OPEN,
                        realised_as: WindowsPartRealisation::Placeholder(WindowsPlaceholderPlan {
                            shown_when: PlanPlaceholderCondition::NoDocument,
                            glyph: WindowsGlyph('\u{E7B8}'),
                            heading: sentence("nothing-open"),
                            explanation: Some(told("nothing-open", true)),
                            button: Some(WindowsPlaceholderButton {
                                action: HerbariumAction::Open.id(),
                                accent: true,
                                because: rule("windows.placeholder.way-out-accented", IDIOMS),
                            }),
                        }),
                        because: rule("windows.part.placeholder", IDIOMS),
                    },
                    WindowsPartPlan {
                        part: PART_UNREADABLE,
                        realised_as: WindowsPartRealisation::Unreadable(WindowsUnreadablePlan {
                            heading: sentence("herbarium-unreadable"),
                            button: Some(HerbariumAction::Open.id()),
                            way_past: None,
                            incomplete: sentence("herbarium-incomplete"),
                        }),
                        because: rule("windows.part.unreadable", IDIOMS),
                    },
                    WindowsPartPlan {
                        part: PART_IN_DOUBT,
                        realised_as: WindowsPartRealisation::InDoubt(WindowsInDoubtPlan {
                            described_in_more_than_one_way: told("herbarium-in-doubt", true),
                            opened_though_damaged: told("herbarium-though-damaged", true),
                        }),
                        because: rule("windows.part.in-doubt", IDIOMS),
                    },
                    WindowsPartPlan {
                        part: PART_LOCKED,
                        realised_as: WindowsPartRealisation::InfoBar(WindowsInfoBarPlan {
                            shown_when: LOCKED.id(),
                            severity: WindowsInfoBarSeverity::Informational,
                            message: told("herbarium-is-locked", true),
                            closable: false,
                            button: Some(HerbariumAction::Unlock.id()),
                        }),
                        because: rule("windows.part.notice", IDIOMS),
                    },
                ],
                housing: Some(WindowsWindowHousingPlan { housing: WindowsHousing::OneDocument, because: rule("windows.window.one-document-for-now", "docs/decisions/0021-windows-tabs-documents.md section 2") }),
                because: rule("windows.frame.browser", "docs/decisions/0005-windows-frontend.md D1"),
            },
            WindowsScenePlan {
                scene: SCENE_PROPERTIES,
                caption: WindowsCaption::Fixed(words("{document} Properties")),
                default_width: 400,
                default_height: 480,
                frame: WindowsFramePlan {
                    bands: list![WindowsBandPlan::WholeClient],
                    classic_menu_bar: list![],
                    because: rule("windows.frame.fact-sheet", "docs/decisions/0005-windows-frontend.md D6.3"),
                },
                parts: list![WindowsPartPlan {
                    part: PART_PROPERTIES,
                    realised_as: WindowsPartRealisation::FactRows,
                    because: rule("windows.part.detail-in-fact-sheet", IDIOMS),
                }],
                housing: None,
                because: rule("windows.frame.fact-sheet", "docs/decisions/0005-windows-frontend.md D6.3"),
            },
        ],
        empty_start: WindowsEmptyStartPlan { frame: SCENE_BROWSER, because: rule("windows.start.browser-with-placeholder", IDIOMS) },
        gathering: list![
            WindowsGatheringPlan {
                action: HerbariumAction::Open.id(),
                steps: list![WindowsGatheringStep::FileDialog(WindowsFileDialogPlan {
                    param: PARAM_FILE,
                    mode: WindowsFileDialogMode::Open,
                    offers: WindowsFileTypes::Documents {
                        kinds: list![HERBARIUM],
                        label: words("Herbaria"),
                        all_files_label: words("All files"),
                    },
                    title: words("Open"),
                    accept_label: words("Open"),
                    initial_folder: WindowsInitialFolder::Suggested,
                })],
                because: rule("windows.gather.files", "docs/decisions/0005-windows-frontend.md D6.5"),
            },
            WindowsGatheringPlan {
                action: HerbariumAction::AddSpecimens.id(),
                steps: list![WindowsGatheringStep::FileDialog(WindowsFileDialogPlan {
                    param: PARAM_SOURCES,
                    mode: WindowsFileDialogMode::OpenMultiple,
                    offers: WindowsFileTypes::Anything,
                    title: sentence("add-specimens"),
                    accept_label: words("Add"),
                    initial_folder: WindowsInitialFolder::Suggested,
                })],
                because: rule("windows.gather.files", "docs/decisions/0005-windows-frontend.md D6.5"),
            },
            WindowsGatheringPlan {
                action: HerbariumAction::ExportTo.id(),
                steps: list![WindowsGatheringStep::FileDialog(WindowsFileDialogPlan {
                    param: PARAM_DESTINATION,
                    mode: WindowsFileDialogMode::PickFolder,
                    offers: WindowsFileTypes::Anything,
                    title: sentence("export-to"),
                    accept_label: words("Select folder"),
                    initial_folder: WindowsInitialFolder::Imposed,
                })],
                because: rule("windows.gather.files", "docs/decisions/0005-windows-frontend.md D6.5"),
            },
            WindowsGatheringPlan {
                action: HerbariumAction::Unlock.id(),
                steps: list![WindowsGatheringStep::Form(WindowsFormPlan {
                    heading: sentence("unlock"),
                    rows: list![WindowsFormRow {
                        param: PARAM_PASSWORD,
                        label: sentence("password"),
                        control: WindowsFormControl::PasswordBox,
                    }],
                    accept_label: sentence("unlock"),
                    cancel_label: words("Cancel"),
                })],
                because: rule("windows.gather.form", "docs/decisions/0005-windows-frontend.md D6.2"),
            },
        ],
        consequences: list![WindowsConsequencePlan {
            action: HerbariumAction::Discard.id(),
            before: WindowsBeforeConsequence::Ask(WindowsPromptPlan {
                heading: words("Permanently delete these specimens?"),
                body: Some(platform_says("They can't be recovered.")),
                buttons: list![
                    WindowsPromptButton {
                        answer: WindowsPromptAnswer::Proceed,
                        label: words("Delete"),
                        is_default: false,
                        is_cancel: false,
                    },
                    WindowsPromptButton {
                        answer: WindowsPromptAnswer::Dismiss,
                        label: words("Cancel"),
                        is_default: true,
                        is_cancel: true,
                    },
                ],
            }),
            because: rule("windows.consequence.ask-if-irreversible", "https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs"),
        }],
        questions: list![WindowsQuestionPlan {
            question: HerbariumQuestion::UnknownSpecies.id(),
            prompt: WindowsPromptPlan {
                heading: sentence("keep-unknown-species"),
                body: Some(told("unknown-species", true)),
                buttons: list![
                    WindowsPromptButton {
                        answer: WindowsPromptAnswer::Choose(HerbariumChoice::KeepAsUnknown.id()),
                        label: sentence("keep-as-unknown").with_access_key('K'),
                        is_default: true,
                        is_cancel: false,
                    },
                    WindowsPromptButton {
                        answer: WindowsPromptAnswer::Choose(HerbariumChoice::DropSpecimens.id()),
                        label: sentence("drop-specimens").with_access_key('D'),
                        is_default: false,
                        is_cancel: false,
                    },
                    WindowsPromptButton {
                        answer: WindowsPromptAnswer::Choose(HerbariumChoice::CancelAdding.id()),
                        label: sentence("cancel-adding"),
                        is_default: false,
                        is_cancel: true,
                    },
                ],
            },
            because: rule("windows.question.button-roles", "https://learn.microsoft.com/windows/apps/develop/ui/controls/dialogs-and-flyouts/dialogs"),
        }],
        jobs: list![
            job(HerbariumOperation::Open, "opening", None),
            job(HerbariumOperation::AddSpecimens, "updating", Some(sentence("add-anyway").with_access_key('A'))),
            job(HerbariumOperation::Export, "exporting", Some(sentence("export-anyway").with_access_key('E'))),
            job(HerbariumOperation::Discard, "discarding", None),
        ],
        job_presentation: WindowsJobPresentationPlan {
            one: words("{activity} “{worked_on}”").with_ellipsis(),
            several: words("{count} operations in progress"),
            waiting: words("Waiting for an answer"),
            ended: WindowsJobEndingWords {
                completed: words("{activity} “{worked_on}” has finished"),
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
                cancelled: words("{activity} “{worked_on}” was cancelled"),
                failed: words("{activity} “{worked_on}” has failed"),
            },
            row: WindowsJobRowPlan {
                line: PlanJobLineOrder { steps: list![
                    step(JobCircumstance::CleaningUp, PlanJobLineAnswer::Told, rule("windows.job.says-first-that-it-cleans-up", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::ToldToStop, PlanJobLineAnswer::Told, rule("windows.job.says-that-it-was-told-to-stop", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::AsksSomething, PlanJobLineAnswer::Told, rule("windows.job.says-that-it-waits-for-an-answer", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::Queued, PlanJobLineAnswer::Told, rule("windows.job.says-why-it-has-not-begun", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::MakesFolders, PlanJobLineAnswer::Told, rule("windows.job.counts-folders-while-making-them", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::HasAmounts, PlanJobLineAnswer::Told, rule("windows.job.says-how-much-is-done", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::StandsStill, PlanJobLineAnswer::PassedOver, rule("windows.job.keeps-its-amounts-while-paused", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                    step(JobCircumstance::Stalled, PlanJobLineAnswer::PassedOver, rule("windows.job.does-not-say-that-it-is-stalled", "docs/decisions/0054-when-a-thing-shows-as-plan-data.md section 2")),
                ] },
                queued: WindowsJobQueuedWords {
                    at_once: words("Waiting for other tasks"),
                    same_device: words("Waiting for another task on the same drive"),
                    unfinished: words("Waiting for tasks that are paused or need attention"),
                },
                of_a_known_total: words("{done} of {total}"),
                of_an_unknown_total: words("{done}"),
                making_folders: words("Making folders: {done} of {total}"),
                making_folders_of_an_unknown_total: words("Making folders: {done}"),
                cancelling: words("Cancelling…"),
                cleaning_up: words("Cleaning up…"),
                cancel_glyph: WindowsGlyph('\u{E711}'),
                cancel: words("Cancel"),
                answer: words("Answer").with_ellipsis(),
                details: words("Details"),
                close_glyph: WindowsGlyph('\u{E8BB}'),
                close: words("Close"),
                because: rule("windows.job.row", PROGRESS),
            },
            report: WindowsJobReportPlan {
                heading: words("Not everything in “{worked_on}” is as you asked"),
                width: 520,
                height: 420,
                now_called: platform_says("It is now “{name}”."),
                not_named_one: platform_says("One more is not named here."),
                not_named_many: platform_says("{count} more are not named here."),
                close: words("Close"),
                because: rule("windows.job.report-in-a-dialog", REMARKS),
            },
            leftover: WindowsLeftoverRowPlan {
                heading: words("Unfinished files left behind"),
                will_try_again: platform_says("The app will try again when it next starts."),
                folder_not_there: platform_says("Look for the disk that these folders are on."),
                given_up: platform_says("If these folders come back, remove what is in them yourself."),
                show_in_folder: words("Show in folder"),
                because: rule("windows.job.leftovers-among-the-jobs", REMARKS),
            },
            progress_frame: WindowsProgressFramePlan {
                caption_of_a_known_total: words("{percent}% complete"),
                width: 440,
                close: words("Close"),
                because: rule("windows.job.progress-frame", PROGRESS),
            },
            notification: WindowsJobNotificationPlan { because: rule("windows.job.notification", PROGRESS) },
            because: rule("windows.job.says-what-and-of-what", PROGRESS),
        },
        job_questions: WindowsJobQuestionsPlan {
            name_taken: WindowsNameTakenPlan {
                prompt: WindowsPromptPlan {
                    heading: words("Replace “{name}”?"),
                    body: Some(platform_says("Something with this name is there already.")),
                    buttons: list![
                        answers(WindowsJobAnswer::Replace, "Replace", 'R', false, false),
                        answers(WindowsJobAnswer::KeepBoth, "Keep both", 'K', false, false),
                        answers(WindowsJobAnswer::Skip, "Skip", 'S', true, false),
                    ],
                },
                about: words("{activity} “{worked_on}”"),
                left: WindowsJobQuestionLeft::SetsAside,
                existing: words("Already there"),
                incoming: words("New"),
                size: words("Size: {size}"),
                modified: words("Modified: {modified}"),
                for_all: words("Do this for all").with_access_key('D'),
                because: rule("windows.job.asks-before-replacing", PROGRESS),
            },
            name_taken_by_a_folder: WindowsNameTakenByAFolderPlan {
                prompt: WindowsPromptPlan {
                    heading: words("“{name}” is a folder"),
                    body: Some(platform_says("A folder with this name is already in “{destination}”. It stays as it is.")),
                    buttons: list![
                        answers(WindowsJobAnswer::KeepBoth, "Keep both", 'K', false, false),
                        answers(WindowsJobAnswer::Skip, "Skip", 'S', true, false),
                    ],
                },
                because: rule("windows.job.never-replaces-a-folder", PROGRESS),
            },
            password: WindowsJobPasswordPlan {
                prompt: WindowsPromptPlan {
                    heading: words("“{locked}” is locked"),
                    body: None,
                    buttons: list![
                        answers(WindowsJobAnswer::Unlock, "Unlock", 'U', true, false),
                        answers(WindowsJobAnswer::KeepLocked, "Keep locked", 'K', false, true),
                    ],
                },
                left: WindowsJobQuestionLeft::PressesItsButton,
                after_a_wrong_one: platform_says("That password was not right."),
                field: words("Password"),
                because: rule("windows.job.asks-for-password", PROGRESS),
            },
            entry_failed: WindowsEntryFailedPlan {
                prompt: WindowsPromptPlan {
                    heading: words("There is a problem with “{item}”"),
                    body: None,
                    buttons: list![
                        answers(WindowsJobAnswer::TryAgain, "Try again", 'T', false, false),
                        answers(WindowsJobAnswer::Skip, "Skip", 'S', true, false),
                        answers(WindowsJobAnswer::StopJob, "Stop", 'P', false, false),
                    ],
                },
                left: WindowsJobQuestionLeft::SetsAside,
                for_all: words("Do this for all").with_access_key('D'),
                because: rule("windows.job.asks-after-a-failure", PROGRESS),
            },
            go_ahead: WindowsGoAheadPlan {
                prompt: WindowsPromptPlan {
                    heading: words("Make {folders} folders?"),
                    body: Some(platform_says("{item_count} items from “{worked_on}” make {folders} folders that it does not list. Removing so many can take a long time.")),
                    buttons: list![
                        WindowsPromptButton { answer: WindowsPromptAnswer::AnswerJob(WindowsJobAnswer::GoAhead), label: words("{go_on}"), is_default: false, is_cancel: false },
                        answers(WindowsJobAnswer::StopJob, "Cancel", 'C', true, true),
                    ],
                },
                about: words("{activity} “{worked_on}”"),
                body_of_one: platform_says("One item from “{worked_on}” makes {folders} folders that it does not list."),
                left: WindowsJobQuestionLeft::PressesItsButton,
                so_far: WindowsGoAheadWords { heading: words("Make more than {folders} folders?"), body: platform_says("The first {item_count} items of “{worked_on}” alone make more than {folders} folders that it does not list. Removing so many can take a long time."), body_of_one: Some(platform_says("The first item of “{worked_on}” alone makes more than {folders} folders that it does not list.")) },
                lacks_bytes: WindowsGoAheadWords { heading: words("Not enough space"), body: platform_says("This takes {needed}, and “{destination}” has {free} free."), body_of_one: None },
                lacks_files: WindowsGoAheadWords { heading: words("Too many files for the disk"), body: platform_says("This makes {needed} files and folders, and “{destination}” has room for {free} more."), body_of_one: Some(platform_says("This makes one file or folder, and “{destination}” has room for {free} more.")) },
                because: rule("windows.job.asks-before-too-much", "docs/decisions/0036-how-much-a-small-archive-may-make.md section 4"),
            },
        },
        quit_with_jobs: None,
        refusals: WindowsRefusalsPlan {
            one: words("{activity} “{worked_on}” has failed"),
            same_operation: words("{activity} has failed"),
            settings_not_saved: words("Settings not saved"),
            other: words("This was not done"),
            line: words("“{name}”: {message}"),
            lines: 3,
            more: platform_says("And {count} more."),
            mistake: platform_says("That is a mistake in this app. Its log says more."),
            close: words("Close"),
            because: rule("windows.refusal.prompt-frame", "docs/decisions/0030-refusals-nobody-waits-for.md item 4"),
        },
        setting_defaults: list![
            SettingDefaultPlan { setting: SETTING_RESOLUTION.id(), value: ParamConstant::Number(300), because: rule("windows.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_WITH_NOTES.id(), value: ParamConstant::Flag(false), because: rule("windows.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CONTENT, value: ParamConstant::Choice(HerbariumChoice::Scans.id()), because: rule("windows.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_FOLDER, value: ParamConstant::NoDirectoryChosen, because: rule("windows.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_CAPTION, value: ParamConstant::Text(""), because: rule("windows.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
            SettingDefaultPlan { setting: SETTING_TRUSTED_SOURCES, value: ParamConstant::Text(""), because: rule("windows.setting.default-as-declared", "docs/decisions/0048-defaults-and-the-platform.md section 3") },
        ],
        settings: Some(WindowsSettingsPlan {
            taken: WindowsSettingsTaken::AtOnce,
            caption: words("Settings"),
            default_width: 720,
            default_height: 480,
            column_width: 1000,
            pages: list![WindowsSettingsPagePlan {
                page: PAGE_EXPORT,
                title: None,
                groups: list![
                    WindowsSettingsGroupPlan {
                        title: Some(title("scans")),
                        rows: list![
                            setting(SETTING_RESOLUTION.id(), "resolution", 'R', WindowsSettingControl::NumberBox),
                            setting(SETTING_WITH_NOTES.id(), "with-notes", 'N', WindowsSettingControl::ToggleSwitch),
                        ],
                    },
                    WindowsSettingsGroupPlan {
                        title: None,
                        rows: list![
                            setting(SETTING_CONTENT, "content", 'C', WindowsSettingControl::ComboBox {
                                choices: list![
                                    WindowsSettingChoicePlan { choice: HerbariumChoice::Scans.id(), label: sentence("scans") },
                                    WindowsSettingChoicePlan { choice: HerbariumChoice::LabelsOnly.id(), label: sentence("labels-only") },
                                ],
                            }),
                            setting(SETTING_FOLDER, "destination", 'D', WindowsSettingControl::FolderButton { choose: words("Choose folder").with_ellipsis(), none: words("None") }),
                            setting(SETTING_CAPTION, "label", 'L', WindowsSettingControl::TextBox),
                        ],
                    },
                ],
            }],
            locked: platform_says("This setting is managed by your organization."),
            no_storage: platform_says("Settings can't be changed now."),
            because: rule("windows.settings.page-of-cards", SETTINGS),
        }),
        row_in_doubt: WindowsRowInDoubtPlan {
            glyph: WindowsGlyph('\u{E7BA}'),
            description: platform_says("This item is described in two different ways."),
            because: rule("windows.collection.overlay-if-in-doubt", IDIOMS),
        },
        spelled_name: WindowsSpelledNamePlan {
            spoken: PlanLabel::platform("Spelled out: {parts}"),
            one_space: PlanLabel::platform("1 space"),
            several_spaces: PlanLabel::platform("{count} spaces"),
            one_character: PlanLabel::platform("character {number}"),
            several_characters: PlanLabel::platform("{count} times character {number}"),
            because: rule("windows.collection.spells-out-what-is-hidden", "docs/decisions/0071-a-name-that-cannot-be-seen.md"),
        },
        automation: WindowsAutomationPlan {
            prog_id: text!("Herbarium.Application"),
            methods: list![
                WindowsDispatchMethod { operation: HerbariumOperation::Open.id(), name: text!("Open"), dispid: 1 },
                WindowsDispatchMethod { operation: HerbariumOperation::AddSpecimens.id(), name: text!("AddSpecimens"), dispid: 2 },
                WindowsDispatchMethod { operation: HerbariumOperation::Export.id(), name: text!("Export"), dispid: 3 },
                WindowsDispatchMethod { operation: HerbariumOperation::Discard.id(), name: text!("Discard"), dispid: 4 },
                WindowsDispatchMethod { operation: HerbariumOperation::Unlock.id(), name: text!("Unlock"), dispid: 5 },
            ],
            because: rule("windows.automation.dispids", "docs/decisions/0005-windows-frontend.md D9"),
        },
    }
}
