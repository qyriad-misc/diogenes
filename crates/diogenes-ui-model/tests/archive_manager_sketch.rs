//! Can the application of `VISION.md` be said in this vocabulary?
//!
//! Two sketches: what M1 needs (`docs/roadmap.md`, "The definition for M1"),
//! and the archive manager the project is for. Neither is the archiver's
//! definition, which is `apps/archiver/definition`'s; they exist so that a
//! change to the vocabulary meets a real application before the archiver does.
//!
//! What could not be said, or only by a detour, is marked `STRAIN` where it
//! was met. 0015 ("Deferred / open") describes each; do not fix one here.

use diogenes_ui_hints::*;
use diogenes_ui_model::*;

// ---- Terse constructors: this file is read for what is said, not how ----

const fn phrase(key: &'static str, title_style: &'static str, sentence_style: &'static str) -> PhraseDeclaration {
    PhraseDeclaration { title_style, sentence_style, ..PhraseDeclaration::new(PhraseKey(key)) }
}

const fn message(key: &'static str, text: &'static str) -> MessageDeclaration {
    MessageDeclaration { text, ..MessageDeclaration::new(MessageKey(key)) }
}

const fn flag(id: &'static str) -> Observable<bool> {
    Observable::new(ObservableId(id))
}

const fn standard(id: &'static str, role: StandardActionRole, group: ActionGroupId, effect: ActionEffect) -> ActionDeclaration {
    ActionDeclaration { naming: ActionNaming::Standard(role), group, effect, ..ActionDeclaration::new(ActionId(id)) }
}

const fn named(id: &'static str, icon: SemanticIcon, group: ActionGroupId, effect: ActionEffect) -> ActionDeclaration {
    // Every named action's phrase has the action's id.
    let naming = ActionNaming::Named { phrase: PhraseKey(id), icon, shortcut: None };
    ActionDeclaration { naming, group, effect, ..ActionDeclaration::new(ActionId(id)) }
}

const fn when(flag: Observable<bool>, action: ActionDeclaration) -> ActionDeclaration {
    ActionDeclaration { enabled: ActionAvailability::When(flag), ..action }
}

const fn in_a_document(action: ActionDeclaration) -> ActionDeclaration {
    ActionDeclaration { enabled: ActionAvailability::InADocument, ..action }
}

const fn performs(operation: &'static str, bindings: &'static [ParamBindingEntry]) -> ActionEffect {
    ActionEffect::Performs { operation: OperationId(operation), bindings }
}

const fn bind(param: &'static str, binding: ParamBinding) -> ParamBindingEntry {
    ParamBindingEntry { param: ParamId(param), binding }
}

const fn matters(action: &'static str, prominence: ActionProminence) -> ActionRelevance {
    ActionRelevance { action: ActionId(action), prominence }
}

/// Every parameter's label has the parameter's id.
const fn param(id: &'static str, value: ParamType, default: ParamDefault) -> ParamDeclaration {
    ParamDeclaration { label: PhraseKey(id), value, default, ..ParamDeclaration::new(ParamId(id)) }
}

const fn job(
    id: &'static str,
    // "Extracting", and "Extract".
    (activity, act): (&'static str, &'static str),
    serves: OperationJobServes,
    target: OperationTarget,
    consequence: OperationConsequence,
    event: &[u8; 4],
    params: &'static [ParamDeclaration],
) -> OperationDeclaration {
    OperationDeclaration {
        target,
        params,
        consequence,
        runs: OperationRuns::AsJob { activity: PhraseKey(activity), act: PhraseKey(act), serves, doubts: OperationJobDoubts::Never },
        scripting: OperationScripting::Scripted {
            apple_event: AppleEventCode { class: FourCharCode(*b"DgAr"), event: FourCharCode(*event) },
            in_shortcuts: true,
        },
        ..OperationDeclaration::new(OperationId(id))
    }
}

const fn with_verb(verb: &'static str, operation: OperationDeclaration) -> OperationDeclaration {
    OperationDeclaration { verb: Some(PhraseKey(verb)), ..operation }
}

/// `go_on` is the button that does it although it may be too much (0051).
const fn that_may_ask(go_on: &'static str, operation: OperationDeclaration) -> OperationDeclaration {
    let OperationRuns::AsJob { activity, act, serves, .. } = operation.runs else { panic!("only a job may ask") };
    OperationDeclaration { runs: OperationRuns::AsJob { activity, act, serves, doubts: OperationJobDoubts::MayAsk { go_on: PhraseKey(go_on) } }, ..operation }
}

const fn choice(id: &'static str) -> ChoiceDeclaration {
    ChoiceDeclaration { label: PhraseKey(id), ..ChoiceDeclaration::new(ChoiceId(id)) }
}

const fn answer(id: &'static str, role: QuestionChoiceRole) -> QuestionChoiceDeclaration {
    QuestionChoiceDeclaration { label: PhraseKey(id), role, ..QuestionChoiceDeclaration::new(ChoiceId(id)) }
}

const fn quantity(id: &'static str, value: CellValueType, summable: bool, standing: ColumnStanding) -> ColumnDeclaration {
    ColumnDeclaration {
        title: PhraseKey(id),
        value,
        alignment: ColumnAlignment::Trailing,
        sort: ColumnSort::ByValue,
        summable,
        standing,
        ..ColumnDeclaration::new(ColumnId(id))
    }
}

const fn fact(id: &'static str, value: CellValueType) -> FactDeclaration {
    FactDeclaration { label: PhraseKey(id), value, ..FactDeclaration::new(FactId(id)) }
}

const fn setting(id: &'static str, value: SettingType, default: ParamConstant) -> SettingDeclaration {
    SettingDeclaration { label: PhraseKey(id), value, default, ..SettingDeclaration::new(SettingId(id)) }
}

const fn property(name: &'static str, code: &[u8; 4], reads: AutomationPropertySource) -> AutomationPropertyDeclaration {
    AutomationPropertyDeclaration { name, code: FourCharCode(*code), reads, offered_on: PlatformSet::ALL }
}

// ---- What both share ----

use ActionProminence::{InView, InViewIfRoom, Reachable};
use ColumnStanding::{AvailableOnRequest, ShownByDefault};
use OperationJobServes::{TheDocument, ThePerson};
use ParamBinding::{Ask, CurrentSelection};
use StandardActionRole as Role;

const ARCHIVE: DocumentKindId = DocumentKindId("archive");
const ENTRIES: CollectionId = CollectionId("entries");
const LIFECYCLE: ActionGroupId = ActionGroupId("lifecycle");
const APPLICATION: ActionGroupId = ActionGroupId("application");
const BENIGN: OperationConsequence = OperationConsequence::Benign;
const IRREVERSIBLE: OperationConsequence = OperationConsequence::Destructive { reversal: OperationReversal::Irreversible };
const OF_ARCHIVE: OperationTarget = OperationTarget::Document(ARCHIVE);
/// It needs nothing that only a listing or a window can give (0044 section 7).
const OF_ARCHIVE_OR_FILES: OperationTarget = OperationTarget::DocumentOrFiles(ARCHIVE);

const ARCHIVE_KIND: DocumentKindDeclaration = DocumentKindDeclaration {
    noun: NounPhrase { one: PhraseKey("archive"), many: PhraseKey("archives") },
    content_types: &[ContentTypeDeclaration {
        uniform_type_identifier: Some("public.zip-archive"),
        extensions: &["zip"],
        ..ContentTypeDeclaration::new("application/zip")
    }],
    ..DocumentKindDeclaration::new(ARCHIVE, DocumentContents::AnArchive, DocumentWindowSharing::MayShare)
};
const NAME: ColumnDeclaration = ColumnDeclaration {
    title: PhraseKey("name"),
    standing: ColumnStanding::Identifying,
    ..ColumnDeclaration::new(ColumnId("name"))
};
const MODIFIED: ColumnDeclaration = ColumnDeclaration {
    alignment: ColumnAlignment::Leading,
    ..quantity("modified", CellValueType::Timestamp, false, ShownByDefault)
};
const OPEN: OperationDeclaration = job(
    "open",
    ("opening", "open"),
    TheDocument,
    OperationTarget::Application,
    BENIGN,
    b"Open",
    &[ParamDeclaration {
        label: PhraseKey("archive"),
        value: ParamType::ExistingFiles { many: false },
        ..ParamDeclaration::new(ParamId("file"))
    }],
);
const OPEN_ACTION: ActionDeclaration = standard("open", Role::Open, LIFECYCLE, performs("open", &[bind("file", Ask)]));
const ABOUT_ACTION: ActionDeclaration = standard("about", Role::About, APPLICATION, ActionEffect::Presents(Presentable::About));
const QUIT_ACTION: ActionDeclaration = standard("quit", Role::Quit, APPLICATION, ActionEffect::RoleDefined);
const NOTHING_OPEN_PART: PlaceholderPart = PlaceholderPart {
    shown_when: PlaceholderCondition::NoDocument,
    heading: PhraseKey("no-archive-open"),
    explanation: Some(MessageKey("no-archive-open")),
    icon: SemanticIcon::Container,
    way_out: Some(ActionId("open")),
    ..PlaceholderPart::new(PartId("nothing-open"))
};
const APPLICATION_CLASS: AutomationClassDeclaration = AutomationClassDeclaration {
    represents: AutomationSubject::Application,
    name: "application",
    code: FourCharCode(*b"capp"),
    properties: &[],
    elements: &[AutomationSubject::Document(ARCHIVE)],
    offered_on: PlatformSet::ALL,
};

// ---- What M1 needs ----

static M1: AppDefinition = AppDefinition {
    component: "diogenes",
    identity: AppIdentityDeclaration::new("org.example.Diogenes"),
    phrases: &[
        phrase("archive", "Archive", "archive"),
        phrase("archives", "Archives", "archives"),
        phrase("file", "File", "file"),
        phrase("files", "Files", "files"),
        phrase("name", "Name", "Name"),
        phrase("size", "Size", "Size"),
        phrase("modified", "Modified", "Modified"),
        phrase("opening", "Opening", "Opening"),
    phrase("open", "Open", "Open"),
        phrase("open-entry", "Open", "Open"),
        phrase("no-archive-open", "No Archive Open", "No archive open"),
    ],
    messages: &[message("no-archive-open", "Open an archive to see what is in it.")],
    observables: &[
        // The way to declare an action and disable it until it works.
        ObservableDeclaration::new(ObservableId("entries-can-be-opened"), ObservableScope::OfADocument),
    ],
    documents: &[ARCHIVE_KIND],
    collections: &[CollectionDeclaration {
        item: NounPhrase { one: PhraseKey("file"), many: PhraseKey("files") },
        columns: &[NAME, quantity("size", CellValueType::ByteCount, true, ShownByDefault), MODIFIED],
        default_sort: (ColumnId("name"), SortDirection::Ascending),
        ..CollectionDeclaration::new(ENTRIES)
    }],
    fact_sheets: &[],
    operations: &[
        OPEN,
        OperationDeclaration {
            target: OF_ARCHIVE,
            params: &[ParamDeclaration {
                label: PhraseKey("files"),
                value: ParamType::Entries { of: ENTRIES },
                ..ParamDeclaration::new(ParamId("entries"))
            }],
            consequence: BENIGN,
            scripting: OperationScripting::NotScripted { reason: "not implemented before M5" },
            ..OperationDeclaration::new(OperationId("open-entry"))
        },
    ],
    groups: &[
        ActionGroupDeclaration { about: ActionGroupAbout::DocumentLifecycle, ..ActionGroupDeclaration::new(LIFECYCLE) },
        ActionGroupDeclaration { about: ActionGroupAbout::Application, ..ActionGroupDeclaration::new(APPLICATION) },
    ],
    actions: &[
        OPEN_ACTION,
        when(
            flag("entries-can-be-opened"),
            named("open-entry", SemanticIcon::Preview, LIFECYCLE, performs("open-entry", &[bind("entries", CurrentSelection)])),
        ),
        ABOUT_ACTION,
        QUIT_ACTION,
    ],
    app_actions: &[matters("open", InView), matters("about", Reachable), matters("quit", Reachable)],
    scenes: &[SceneDeclaration::Browser(BrowserSceneDeclaration {
        document: ARCHIVE,
        collection: CollectionPart {
            collection: ENTRIES,
            activation: ActionId("open-entry"),
            ..CollectionPart::new(PartId("entry-list"))
        },
        placeholders: &[NOTHING_OPEN_PART],
        ..BrowserSceneDeclaration::new(SceneId("browser"))
    })],
    questions: &[],
    settings: SettingsDeclaration { pages: &[], without_page: &[] },
    automation: AutomationDeclaration { classes: &[APPLICATION_CLASS] },
};
const _: () = M1.assert_well_formed();

// ---- The archive manager ----

const CONTENT: ActionGroupId = ActionGroupId("content");
const ENTRY: ActionGroupId = ActionGroupId("entry");
const VIEW: ActionGroupId = ActionGroupId("view");
const CAN_MODIFY: Observable<bool> = flag("archive-can-be-modified");
const READ_ONLY: Observable<bool> = flag("archive-is-read-only");
const SELECTED: Observable<bool> = flag("anything-selected");
/// "Selected, and the archive can be modified": one observable per combination,
/// derived by the app. The vocabulary has no "and", on purpose (0001 D1.1).
const SELECTED_AND_CAN_MODIFY: Observable<bool> = flag("selection-can-be-modified");
const DETAILS_SHOWN: Observable<bool> = flag("details-shown");
const FACTS: FactSheetId = FactSheetId("archive-facts");

const FORMATS: &[ChoiceDeclaration] = &[choice("zip"), choice("tar-zst"), choice("seven-zip")];
const ENTRIES_PARAM: ParamDeclaration = param("entries", ParamType::Entries { of: ENTRIES }, ParamDefault::Required);
/// 0002 "Consequences" (0007): a backend chosen for one job.
const BACKEND: ParamDeclaration =
    param("backend", ParamType::Text(TextRule::Identifier), ParamDefault::Fixed(ParamConstant::Text("automatic")));
/// None is a complete answer (0042).
const PASSWORD: ParamDeclaration = param("password", ParamType::Secret, ParamDefault::Absent { means: MessageKey("no-password") });

const COMPRESS_PARAMS: &[ParamDeclaration] = &[
    param("sources", ParamType::ExistingFiles { many: true }, ParamDefault::Required),
    param("destination-file", ParamType::NewFile { kind: ARCHIVE }, ParamDefault::Computed { described: MessageKey("archive-beside-its-files") }),
    param("format", ParamType::Choice(FORMATS), ParamDefault::FromSetting(SettingId("default-format"))),
    // STRAIN: which levels exist, and whether a password is possible, depends
    // on the format. A parameter cannot say that it depends on another.
    param("level", ParamType::Number { min: 0, max: 9 }, ParamDefault::Fixed(ParamConstant::Number(6))),
    PASSWORD,
];

static ARCHIVE_MANAGER: AppDefinition = AppDefinition {
    phrases: PHRASES,
    messages: &[
        message("no-archive-open", "Open an archive to see what is in it, or drop files here to make one."),
        message("archive-is-read-only", "{archive} can be read but not changed."),
        message("entry-was-edited", "{entry} was changed after you opened it. Until the archive is updated, only a temporary copy has the change."),
        message("archive-beside-its-files", "The archive goes to the folder that the first of the files is in, and has the name of that file."),
        message("no-password", "Encrypted files are left out, and a new archive is not encrypted."),
        message(
            "extracts-smartly",
            "The files go to the folder that the archive is in, or to a new folder there if they would otherwise lie about loose.",
        ),
        message("smart-extract", "Makes a folder only if the archive does not already hold a single one."),
    ],
    observables: &[
        ObservableDeclaration::new(CAN_MODIFY.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(READ_ONLY.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(SELECTED.id(), ObservableScope::OfADocument),
        ObservableDeclaration::new(SELECTED_AND_CAN_MODIFY.id(), ObservableScope::OfADocument),
        ObservableDeclaration {
            source: ObservableSource::ToggledByUser { initially: false },
            ..ObservableDeclaration::new(DETAILS_SHOWN.id(), ObservableScope::OfTheApp)
        },
    ],
    collections: &[CollectionDeclaration {
        item: NounPhrase { one: PhraseKey("file"), many: PhraseKey("files") },
        shape: CollectionShape::Hierarchical,
        columns: &[
            NAME,
            quantity("size", CellValueType::ByteCount, true, ShownByDefault),
            quantity("packed-size", CellValueType::ByteCount, true, AvailableOnRequest),
            quantity("ratio", CellValueType::Ratio, false, AvailableOnRequest),
            MODIFIED,
            ColumnDeclaration {
                title: PhraseKey("kind"),
                value: CellValueType::Kind,
                standing: ShownByDefault,
                ..ColumnDeclaration::new(ColumnId("kind"))
            },
            ColumnDeclaration {
                title: PhraseKey("encrypted"),
                value: CellValueType::Flag,
                sort: ColumnSort::ByValue,
                standing: AvailableOnRequest,
                ..ColumnDeclaration::new(ColumnId("encrypted"))
            },
            ColumnDeclaration {
                title: PhraseKey("method"),
                standing: AvailableOnRequest,
                ..ColumnDeclaration::new(ColumnId("method"))
            },
            ColumnDeclaration {
                title: PhraseKey("checksum"),
                sort: ColumnSort::NotSortable,
                standing: AvailableOnRequest,
                ..ColumnDeclaration::new(ColumnId("checksum"))
            },
        ],
        default_sort: (ColumnId("name"), SortDirection::Ascending),
        ..CollectionDeclaration::new(ENTRIES)
    }],
    fact_sheets: &[FactSheetDeclaration {
        facts: &[
            fact("format", CellValueType::Text),
            fact("files", CellValueType::Count),
            fact("folders", CellValueType::Count),
            fact("size", CellValueType::ByteCount),
            fact("packed-size", CellValueType::ByteCount),
            fact("ratio", CellValueType::Ratio),
            fact("modified", CellValueType::Timestamp),
            fact("encrypted", CellValueType::Flag),
            fact("comment", CellValueType::Text),
        ],
        ..FactSheetDeclaration::new(FACTS)
    }],
    operations: OPERATIONS,
    groups: &[
        ActionGroupDeclaration { about: ActionGroupAbout::DocumentLifecycle, ..ActionGroupDeclaration::new(LIFECYCLE) },
        ActionGroupDeclaration { noun: Some(PhraseKey("archive")), ..ActionGroupDeclaration::new(CONTENT) },
        ActionGroupDeclaration {
            about: ActionGroupAbout::Selection,
            noun: Some(PhraseKey("file")),
            ..ActionGroupDeclaration::new(ENTRY)
        },
        ActionGroupDeclaration { about: ActionGroupAbout::Presentation, ..ActionGroupDeclaration::new(VIEW) },
        ActionGroupDeclaration { about: ActionGroupAbout::Application, ..ActionGroupDeclaration::new(APPLICATION) },
    ],
    actions: ACTIONS,
    app_actions: &[
        matters("open", InView),
        matters("new", InViewIfRoom),
        matters("replace-with-archive", Reachable),
        matters("open-recent", Reachable),
        matters("preferences", Reachable),
        matters("about", Reachable),
        matters("quit", Reachable),
    ],
    scenes: &[
        SceneDeclaration::Browser(BrowserSceneDeclaration {
            document: ARCHIVE,
            collection: CollectionPart {
                collection: ENTRIES,
                // STRAIN: on a folder this means "go in", on an archive "open it
                // here", on anything else "open it with its app". One action,
                // and the app tells them apart; a platform that wants another
                // word for each in its context menu has nothing to read.
                activation: ActionId("open-entry"),
                selection_actions: &[
                    matters("open-entry", InView),
                    matters("extract-selection-to", InView),
                    matters("rename", Reachable),
                    matters("delete", Reachable),
                ],
                drag_out: Some(DragOutDeclaration {
                    performs: OperationId("extract"),
                    destination: ParamId("destination"),
                    entries: ParamId("entries"),
                    offered_on: PlatformSet::ALL,
                }),
                // STRAIN: a read-only archive takes no files, and only an
                // action can say when it is available.
                drop_in: Some(DropInDeclaration {
                    performs: OperationId("add"),
                    sources: ParamId("sources"),
                    offered_on: PlatformSet::ALL,
                }),
                ..CollectionPart::new(PartId("entry-list"))
            },
            location: Some(LocationPart::new(PartId("location"))),
            filter: Some(FilterPart::new(PartId("filter"))),
            // STRAIN: `show-details` toggles `details-shown`, and nothing here
            // says that this part is what it shows.
            detail: Some(DetailPart {
                describes: DetailSubject::SelectionElseDocument,
                facts: FACTS,
                ..DetailPart::new(PartId("details"))
            }),
            placeholders: &[NOTHING_OPEN_PART],
            notices: &[NoticePart {
                shown_when: READ_ONLY,
                message: MessageKey("archive-is-read-only"),
                ..NoticePart::new(PartId("read-only"))
            }],
            actions: &[
                matters("extract-here", InView),
                matters("extract-to", InViewIfRoom),
                matters("add", InViewIfRoom),
                matters("find", InViewIfRoom),
                matters("test", Reachable),
                matters("properties", Reachable),
                matters("show-details", Reachable),
                matters("close", Reachable),
            ],
            ..BrowserSceneDeclaration::new(SceneId("browser"))
        }),
        SceneDeclaration::FactSheet(FactSheetSceneDeclaration {
            document: ARCHIVE,
            detail: DetailPart { facts: FACTS, ..DetailPart::new(PartId("properties-facts")) },
            actions: &[matters("close", Reachable)],
            ..FactSheetSceneDeclaration::new(SceneId("properties"))
        }),
    ],
    questions: &[
        // 0013: `OpenDisposition::Ask`.
        QuestionDeclaration {
            heading: PhraseKey("open-or-extract"),
            choices: &[
                answer("browse", QuestionChoiceRole::Proceed),
                answer("extract-here", QuestionChoiceRole::Alternative),
                answer("cancel", QuestionChoiceRole::Cancel),
            ],
            if_dismissed: ChoiceId("cancel"),
            ..QuestionDeclaration::new(QuestionId("open-or-extract"))
        },
        // An entry opened "in place" was edited by the app that opened it.
        QuestionDeclaration {
            heading: PhraseKey("update-archive"),
            body: Some(MessageKey("entry-was-edited")),
            choices: &[answer("update", QuestionChoiceRole::Proceed), answer("not-now", QuestionChoiceRole::Decline)],
            if_dismissed: ChoiceId("not-now"),
            ..QuestionDeclaration::new(QuestionId("update-archive"))
        },
        // STRAIN: "The archive is intact." has no home. It is an event, so not a
        // notice; and a question whose one answer is "OK" is not a question.
    ],
    settings: SettingsDeclaration {
        pages: &[SettingsPageDeclaration {
            title: PhraseKey("extracting"),
            icon: SemanticIcon::Extract,
            groups: &[SettingsGroupDeclaration {
                title: None,
                settings: &[
                    SettingDeclaration {
                        explanation: Some(MessageKey("smart-extract")),
                        ..setting("smart-extract", SettingType::Flag, ParamConstant::Flag(true))
                    },
                    setting("show-extracted", SettingType::Flag, ParamConstant::Flag(false)),
                    setting("default-format", SettingType::Choice(FORMATS), ParamConstant::Choice(ChoiceId("zip"))),
                ],
                offered_on: PlatformSet::ALL,
            }],
            ..SettingsPageDeclaration::new(SettingsPageId("extracting"))
        }],
        // 0002 Deferred 8, 0007: stored as text until a page can show it.
        without_page: &[setting("backend-order", SettingType::Text, ParamConstant::Text(""))],
    },
    automation: AutomationDeclaration {
        classes: &[
            AutomationClassDeclaration {
                properties: &[property("backend order", b"DgBo", AutomationPropertySource::Setting(SettingId("backend-order")))],
                ..APPLICATION_CLASS
            },
            AutomationClassDeclaration {
                represents: AutomationSubject::Document(ARCHIVE),
                name: "archive",
                code: FourCharCode(*b"DgDo"),
                properties: &[
                    property("read only", b"DgRo", AutomationPropertySource::Observable(READ_ONLY.id())),
                    property("file count", b"DgFc", AutomationPropertySource::Fact { sheet: FACTS, fact: FactId("files") }),
                ],
                elements: &[AutomationSubject::Item(ENTRIES)],
                offered_on: PlatformSet::ALL,
            },
            AutomationClassDeclaration {
                represents: AutomationSubject::Item(ENTRIES),
                name: "entry",
                code: FourCharCode(*b"DgEn"),
                properties: &[
                    property("name", b"pnam", AutomationPropertySource::Column(ColumnId("name"))),
                    property("packed size", b"DgPs", AutomationPropertySource::Column(ColumnId("packed-size"))),
                ],
                elements: &[],
                offered_on: PlatformSet::ALL,
            },
        ],
    },
    ..M1
};
const _: () = ARCHIVE_MANAGER.assert_well_formed();

const OPERATIONS: &[OperationDeclaration] = &[
    OPEN,
    that_may_ask("extract-anyway", with_verb("extract", job(
        "extract",
        ("extracting", "extract"),
        ThePerson,
        OF_ARCHIVE_OR_FILES,
        BENIGN,
        b"Extr",
        &[
            ParamDeclaration { default: ParamDefault::Fixed(ParamConstant::Everything), ..ENTRIES_PARAM },
            // Smart extract is how this is computed (0002 D2.1).
            param("destination", ParamType::DestinationDirectory, ParamDefault::Computed { described: MessageKey("extracts-smartly") }),
            param("show-extracted", ParamType::Flag, ParamDefault::FromSetting(SettingId("show-extracted"))),
            PASSWORD,
            BACKEND,
        ],
    ))),
    that_may_ask("add-anyway", with_verb("add-verb", job(
        "add",
        // Whatever changes an archive is said of the archive, whose name follows.
        ("updating", "update"),
        ThePerson,
        OF_ARCHIVE_OR_FILES,
        BENIGN,
        b"AddF",
        &[param("sources", ParamType::ExistingFiles { many: true }, ParamDefault::Required), BACKEND],
    ))),
    job("delete", ("updating", "update"), ThePerson, OF_ARCHIVE, IRREVERSIBLE, b"Dele", &[ENTRIES_PARAM]),
    job(
        "rename",
        ("updating", "update"),
        ThePerson,
        OF_ARCHIVE,
        BENIGN,
        b"Renm",
        &[ENTRIES_PARAM, param("name", ParamType::Text(TextRule::EntryName), ParamDefault::Required)],
    ),
    job("test", ("testing", "test"), ThePerson, OF_ARCHIVE_OR_FILES, BENIGN, b"Test", &[PASSWORD, BACKEND]),
    // To a temporary copy, from the user's point of view in place.
    that_may_ask("open-entry-anyway", job("open-entry", ("opening", "open"), TheDocument, OF_ARCHIVE, BENIGN, b"OpEn", &[ENTRIES_PARAM])),
    that_may_ask("compress-anyway", job("compress", ("compressing", "compress"), ThePerson, OperationTarget::Application, BENIGN, b"Cmpr", COMPRESS_PARAMS)),
    // Compress in place: the sources go once the archive is whole. STRAIN: an
    // operation of its own, because a consequence cannot follow from a
    // parameter ("and delete the originals").
    that_may_ask("replace-anyway", with_verb("replace", job(
        "replace-with-archive",
        ("compressing", "compress"),
        ThePerson,
        OperationTarget::Application,
        OperationConsequence::Destructive { reversal: OperationReversal::RecoverableFromTrash },
        b"Repl",
        COMPRESS_PARAMS,
    ))),
];

const ACTIONS: &[ActionDeclaration] = &[
    standard("new", Role::New, LIFECYCLE, performs("compress", &[bind("sources", Ask), bind("destination-file", Ask), bind("format", Ask)])),
    OPEN_ACTION,
    standard("open-recent", Role::OpenRecent, LIFECYCLE, ActionEffect::RoleDefined),
    standard("close", Role::Close, LIFECYCLE, ActionEffect::RoleDefined),
    in_a_document(named("extract-here", SemanticIcon::Extract, CONTENT, performs("extract", &[]))),
    in_a_document(named("extract-to", SemanticIcon::Extract, CONTENT, performs("extract", &[bind("destination", Ask)]))),
    when(CAN_MODIFY, named("add", SemanticIcon::Insert, CONTENT, performs("add", &[bind("sources", Ask)]))),
    in_a_document(named("test", SemanticIcon::Verify, CONTENT, performs("test", &[]))),
    in_a_document(
        standard("properties", Role::Properties, CONTENT, ActionEffect::Presents(Presentable::Scene(SceneId("properties")))),
    ),
    standard("find", Role::Find, CONTENT, ActionEffect::RoleDefined),
    named("replace-with-archive", SemanticIcon::Container, CONTENT, performs("replace-with-archive", &[bind("sources", Ask)])),
    // STRAIN: "Open With" is a list the platform makes, like Open Recent, and
    // there is no role for it; "Copy" and "Paste" have roles and nothing to
    // perform, since no parameter can be bound to the clipboard.
    when(SELECTED, named("open-entry", SemanticIcon::Preview, ENTRY, performs("open-entry", &[bind("entries", CurrentSelection)]))),
    when(
        SELECTED,
        named(
            "extract-selection-to",
            SemanticIcon::Extract,
            ENTRY,
            performs("extract", &[bind("entries", CurrentSelection), bind("destination", Ask)]),
        ),
    ),
    when(
        SELECTED_AND_CAN_MODIFY,
        standard("rename", Role::Rename, ENTRY, performs("rename", &[bind("entries", CurrentSelection), bind("name", Ask)])),
    ),
    when(SELECTED_AND_CAN_MODIFY, standard("delete", Role::Delete, ENTRY, performs("delete", &[bind("entries", CurrentSelection)]))),
    named("show-details", SemanticIcon::Document, VIEW, ActionEffect::Toggles(DETAILS_SHOWN)),
    standard("preferences", Role::Preferences, APPLICATION, ActionEffect::Presents(Presentable::Settings)),
    ABOUT_ACTION,
    QUIT_ACTION,
];

const PHRASES: &[PhraseDeclaration] = &[
    phrase("archive", "Archive", "archive"),
    phrase("archives", "Archives", "archives"),
    phrase("file", "File", "file"),
    phrase("files", "Files", "files"),
    phrase("folders", "Folders", "folders"),
    phrase("name", "Name", "Name"),
    phrase("size", "Size", "Size"),
    phrase("packed-size", "Packed Size", "Packed size"),
    phrase("ratio", "Packed to", "Packed to"),
    phrase("modified", "Modified", "Modified"),
    phrase("kind", "Kind", "Kind"),
    phrase("encrypted", "Encrypted", "Encrypted"),
    phrase("method", "Method", "Method"),
    phrase("checksum", "Checksum", "Checksum"),
    phrase("comment", "Comment", "Comment"),
    phrase("format", "Format", "Format"),
    phrase("default-format", "Format for New Archives", "Format for new archives"),
    phrase("zip", "ZIP", "ZIP"),
    phrase("tar-zst", "tar.zst", "tar.zst"),
    phrase("seven-zip", "7z", "7z"),
    phrase("level", "Compression Level", "Compression level"),
    phrase("password", "Password", "Password"),
    phrase("backend", "Backend", "Backend"),
    phrase("backend-order", "Order of Backends", "Order of backends"),
    phrase("entries", "Files", "Files"),
    phrase("sources", "Files to Add", "Files to add"),
    phrase("destination", "Destination", "Destination"),
    phrase("destination-file", "Archive", "Archive"),
    phrase("smart-extract", "Choose the Folder by the Contents", "Choose the folder by the contents"),
    phrase("show-extracted", "Show Extracted Files", "Show extracted files"),
    phrase("opening", "Opening", "Opening"),
    phrase("open", "Open", "Open"),
    phrase("extracting", "Extracting", "Extracting"),
    phrase("updating", "Updating", "Updating"),
    phrase("extract-anyway", "Extract Anyway", "Extract anyway"),
    phrase("add-anyway", "Add Anyway", "Add anyway"),
    phrase("open-entry-anyway", "Open Anyway", "Open anyway"),
    phrase("compress-anyway", "Compress Anyway", "Compress anyway"),
    phrase("replace-anyway", "Replace Anyway", "Replace anyway"),
    phrase("testing", "Testing", "Testing"),
    phrase("compressing", "Compressing", "Compressing"),
    phrase("compress", "Compress", "Compress"),
    phrase("extract", "Extract", "Extract"),
    phrase("add-verb", "Add", "Add"),
    phrase("replace", "Replace", "Replace"),
    phrase("extract-here", "Extract Here", "Extract here"),
    phrase("extract-to", "Extract To", "Extract to"),
    phrase("extract-selection-to", "Extract Selected To", "Extract selected to"),
    phrase("add", "Add Files", "Add files"),
    phrase("test", "Test", "Test"),
    phrase("replace-with-archive", "Replace with Archive", "Replace with archive"),
    phrase("open-entry", "Open", "Open"),
    phrase("show-details", "Show Details", "Show details"),
    phrase("no-archive-open", "No Archive Open", "No archive open"),
    phrase("open-or-extract", "Open or Extract?", "Open or extract?"),
    phrase("browse", "Open", "Open"),
    phrase("update-archive", "Update Archive?", "Update archive?"),
    phrase("update", "Update", "Update"),
    phrase("not-now", "Not Now", "Not now"),
    phrase("cancel", "Cancel", "Cancel"),
];

/// The compiler has checked both. This holds them to 0002 D10.4's C6 and C7 as
/// well, as far as a definition alone can be: every action is relevant
/// somewhere, and binds what its operation requires.
#[test]
fn both_sketches_leave_no_action_out_and_no_required_parameter_unbound() {
    for definition in [&M1, &ARCHIVE_MANAGER] {
        let mut relevant: Vec<ActionId> = definition.app_actions.iter().map(|relevance| relevance.action).collect();
        for scene in definition.scenes {
            match scene {
                SceneDeclaration::Browser(browser) => {
                    relevant.push(browser.collection.activation);
                    relevant.extend(browser.collection.selection_actions.iter().chain(browser.actions).map(|relevance| relevance.action));
                }
                SceneDeclaration::FactSheet(sheet) => relevant.extend(sheet.actions.iter().map(|relevance| relevance.action)),
            }
        }
        for action in definition.actions {
            assert!(relevant.contains(&action.id), "{:?} is relevant nowhere", action.id);

            let ActionEffect::Performs { operation, bindings } = action.effect else { continue };
            let operation = definition.operations.iter().find(|declared| declared.id == operation).unwrap();
            for param in operation.params.iter().filter(|param| param.default == ParamDefault::Required) {
                assert!(bindings.iter().any(|entry| entry.param == param.id), "{:?} leaves {:?} unbound", action.id, param.id);
            }
        }
    }
}
