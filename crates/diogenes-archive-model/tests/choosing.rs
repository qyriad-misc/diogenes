//! `choose_backend`, as tables (0007 D4; 0014 items 4 and 7).

use diogenes_archive_model::{
    ArchiveAppleDoublePresence, ArchiveContentsFacts, ArchiveContentsFindings, ArchiveContainer, ArchiveDelegateId, ArchiveDocumentBackendState, ArchiveFormat, ArchiveListingSeal,
    ArchiveModifiability, ArchiveOpenOptions, ArchiveReported, ArchiveSessionFacts, ArchiveVerb, BackendBuildIdentity, BackendCandidate,
    BackendChoice, BackendChoiceRequest, BackendExclusion, BackendExclusionOrigin, BackendFactsPredicate, BackendId, BackendResolution,
    BackendRule, BackendRuleId, BackendRuleOrigin as Origin, BackendRulePlatform as On, BackendRuleScope, EntryIndependence,
    EntryMetadataSurface, JobArchiveFingerprint, choose_backend, governing_rule,
};

fn format(container: ArchiveContainer) -> ArchiveFormat {
    ArchiveFormat { container, filters: Vec::new() }
}

fn zip() -> ArchiveFormat {
    format(ArchiveContainer::Zip)
}

fn backend(id: &str) -> BackendCandidate {
    BackendCandidate::Backend(BackendId(id.to_owned()))
}

fn delegate(id: &str) -> BackendCandidate {
    BackendCandidate::Delegate(ArchiveDelegateId(id.to_owned()))
}

fn anywhere() -> BackendRuleScope {
    BackendRuleScope::default()
}

fn rule(id: &str, origin: Origin, when: BackendRuleScope, order: &[BackendCandidate]) -> BackendRule {
    BackendRule { id: BackendRuleId(id.to_owned()), when, order: order.to_vec(), because: format!("{id} says so"), origin }
}

fn excluding(candidate: BackendCandidate, scope: BackendRuleScope) -> BackendExclusion {
    BackendExclusion { candidate, scope, because: "it crashed".to_owned(), origin: BackendExclusionOrigin::HealthLedger }
}

fn request(verb: ArchiveVerb) -> BackendChoiceRequest {
    BackendChoiceRequest { platform: On::Macos, verb, format: None }
}

fn listed(format: ArchiveFormat, apple_double: ArchiveAppleDoublePresence) -> ArchiveDocumentBackendState {
    let build = BackendBuildIdentity { version: "1".to_owned(), loaded_from: None, codecs: Vec::new() };
    let facts = ArchiveSessionFacts {
        format,
        independence: EntryIndependence::Independent,
        modifiability: ArchiveModifiability::CarryOverRewrite,
        encryption: ArchiveReported::NotStored,
        reports: EntryMetadataSurface::default(),
        compares_descriptions: true,
        anomalies: Vec::new(),
        contents: ArchiveContentsFacts::Known(ArchiveContentsFindings { methods: Vec::new(), apple_double, anomalies: Vec::new() }),
    };
    ArchiveDocumentBackendState {
        seal: ArchiveListingSeal {
            backend: BackendId("rust-zip".to_owned()),
            build: build.clone(),
            options: ArchiveOpenOptions::default(),
            archive: JobArchiveFingerprint { size: 1, modified: None, zip_central_directory: None },
            entries: 1,
            digest: 7,
        },
        resolution: BackendResolution {
            chosen: backend("rust-zip"),
            build,
            facts: Some(facts.clone()),
            passed_over: Vec::new(),
            governed_by: None,
            hand_off: None,
        },
        facts,
    }
}

fn chain(choice: &BackendChoice) -> Vec<&str> {
    let BackendChoice::Chain { rules, .. } = choice else { panic!("not a chain: {choice:?}") };
    rules.iter().map(|rule| rule.id.0.as_str()).collect()
}

/// D4.1: origin, then how much the scope asks about, then file order.
#[test]
fn rules_are_ordered_by_origin_then_specificity_then_place_in_the_file() {
    let on_macos = BackendRuleScope { platform: Some(On::Macos), ..anywhere() };
    let listing_on_macos = BackendRuleScope { verb: Some(ArchiveVerb::List), ..on_macos.clone() };
    let rules = [
        rule("shipped, first", Origin::ShippedDefault, anywhere(), &[]),
        rule("shipped, second", Origin::ShippedDefault, anywhere(), &[]),
        rule("shipped, most specific", Origin::ShippedDefault, listing_on_macos.clone(), &[]),
        rule("shipped, specific", Origin::ShippedDefault, on_macos, &[]),
        rule("for this job", Origin::JobOverride, anywhere(), &[]),
        rule("the user's", Origin::UserSetting, anywhere(), &[]),
        rule("a script's", Origin::Automation, anywhere(), &[]),
        rule("for Windows", Origin::JobOverride, BackendRuleScope { platform: Some(On::Windows), ..anywhere() }, &[]),
        rule("for extracting", Origin::JobOverride, BackendRuleScope { verb: Some(ArchiveVerb::ExtractAll), ..anywhere() }, &[]),
    ];
    let order = [
        "for this job",
        "a script's",
        "the user's",
        "shipped, most specific",
        "shipped, specific",
        "shipped, first",
        "shipped, second",
    ];
    assert_eq!(chain(&choose_backend(&request(ArchiveVerb::List), &rules, &[], None)), order);
}

/// 0014 item 4: every rule that could govern goes along, and the worker picks.
#[test]
fn while_the_format_is_unknown_the_chain_carries_a_rule_for_each() {
    let of = |container| BackendRuleScope { format: Some(format(container)), ..anywhere() };
    let rules = [
        rule("anything", Origin::ShippedDefault, anywhere(), &[backend("libarchive")]),
        rule("zip", Origin::ShippedDefault, of(ArchiveContainer::Zip), &[backend("rust-zip")]),
        rule("rar", Origin::ShippedDefault, of(ArchiveContainer::Rar), &[backend("libarchive")]),
        rule(
            "needs facts",
            Origin::JobOverride,
            BackendRuleScope { facts: Some(BackendFactsPredicate::CarriesAppleDouble), ..anywhere() },
            &[],
        ),
    ];
    let choice = choose_backend(&request(ArchiveVerb::ExtractAll), &rules, &[], None);
    assert_eq!(chain(&choice), ["zip", "rar", "anything"]);

    let BackendChoice::Chain { rules: carried, .. } = &choice else { unreachable!() };
    for (container, governs) in [(ArchiveContainer::Zip, "zip"), (ArchiveContainer::Rar, "rar"), (ArchiveContainer::Cab, "anything")] {
        assert_eq!(governing_rule(carried, &format(container)).map(|rule| rule.id.0.as_str()), Some(governs));
    }

    // Known, because it is to be created: the governing rule alone, or nothing.
    let create = |container| BackendChoiceRequest { format: Some(format(container)), ..request(ArchiveVerb::Create) };
    assert_eq!(chain(&choose_backend(&create(ArchiveContainer::Zip), &rules, &[], None)), ["zip"]);
    assert_eq!(chain(&choose_backend(&create(ArchiveContainer::Zip), &rules[2..], &[], None)), [""; 0]);
}

/// D4.3, and 0014 item 4.2 for the exception.
#[test]
fn a_listed_document_is_pinned_to_the_backend_that_listed_it_except_to_be_listed_again() {
    let known = listed(zip(), ArchiveAppleDoublePresence::Inline);
    let rules = [
        rule("zip", Origin::ShippedDefault, BackendRuleScope { format: Some(zip()), ..anywhere() }, &[backend("libarchive")]),
        rule("tar", Origin::JobOverride, BackendRuleScope { format: Some(format(ArchiveContainer::Tar)), ..anywhere() }, &[]),
        rule("apple", Origin::JobOverride, BackendRuleScope { facts: Some(BackendFactsPredicate::CarriesAppleDouble), ..anywhere() }, &[]),
    ];

    for verb in [ArchiveVerb::ReadEntries, ArchiveVerb::ExtractAll, ArchiveVerb::Rewrite, ArchiveVerb::Test] {
        let choice = choose_backend(&request(verb), &rules[..2], &[], Some(&known));
        let pinned = BackendChoice::Pinned { seal: known.seal.clone(), hand_off: Some(rules[0].clone()), exclusions: Vec::new() };
        assert_eq!(choice, pinned, "{verb:?}");
    }
    let no_rule = choose_backend(&request(ArchiveVerb::Test), &[], &[], Some(&known));
    assert_eq!(no_rule, BackendChoice::Pinned { seal: known.seal.clone(), hand_off: None, exclusions: Vec::new() });

    // It may be another file by now: neither its format nor its facts hold.
    assert_eq!(chain(&choose_backend(&request(ArchiveVerb::List), &rules, &[], Some(&known))), ["tar", "zip"]);
    // Another archive altogether.
    let create = BackendChoiceRequest { format: Some(zip()), ..request(ArchiveVerb::Create) };
    assert_eq!(chain(&choose_backend(&create, &rules, &[], Some(&known))), ["zip"]);
}

/// D4.5.
#[test]
fn a_delegate_is_chosen_for_a_whole_verb_when_it_comes_first() {
    let with_metadata = listed(zip(), ArchiveAppleDoublePresence::Sequestered);
    let without = listed(zip(), ArchiveAppleDoublePresence::None);
    let general = rule("zip", Origin::ShippedDefault, anywhere(), &[backend("rust-zip"), delegate("macos-ditto")]);
    let ditto = rule(
        "ditto",
        Origin::ShippedDefault,
        BackendRuleScope { facts: Some(BackendFactsPredicate::CarriesAppleDouble), ..anywhere() },
        &[delegate("macos-ditto"), delegate("gnome-autoar"), backend("rust-zip")],
    );
    let rules = [general.clone(), ditto.clone()];
    let id = |id: &str| ArchiveDelegateId(id.to_owned());
    let pinned = |known: &ArchiveDocumentBackendState, rule: &BackendRule, exclusions: &[BackendExclusion]| BackendChoice::Pinned {
        seal: known.seal.clone(),
        hand_off: Some(rule.clone()),
        exclusions: exclusions.to_vec(),
    };
    let by = |delegate: &str, otherwise| BackendChoice::Delegate { delegate: id(delegate), rule: ditto.clone(), otherwise: Box::new(otherwise) };

    let extract = request(ArchiveVerb::ExtractAll);
    let both = by("macos-ditto", by("gnome-autoar", pinned(&with_metadata, &ditto, &[])));
    assert_eq!(choose_backend(&extract, &rules, &[], Some(&with_metadata)), both);
    // Nobody has gone through the entries yet, so nobody can say (0037 item 7).
    let mut not_yet_known = with_metadata.clone();
    not_yet_known.facts.contents = ArchiveContentsFacts::AfterAllEntries;
    assert_eq!(choose_backend(&extract, &rules, &[], Some(&not_yet_known)), pinned(&not_yet_known, &general, &[]));
    // The facts say no; a backend comes first; the verb is about entries.
    assert_eq!(choose_backend(&extract, &rules, &[], Some(&without)), pinned(&without, &general, &[]));
    let read = choose_backend(&request(ArchiveVerb::ReadEntries), &rules, &[], Some(&with_metadata));
    assert_eq!(read, pinned(&with_metadata, &ditto, &[]));

    // An excluded one is stepped over, and the exclusion travels.
    let excluded = [excluding(delegate("macos-ditto"), anywhere())];
    let choice = choose_backend(&extract, &rules, &excluded, Some(&with_metadata));
    assert_eq!(choice, by("gnome-autoar", pinned(&with_metadata, &ditto, &excluded)));

    // Creating: a chain behind it. With the format unknown: no delegate.
    let create = BackendChoiceRequest { format: Some(zip()), ..request(ArchiveVerb::Create) };
    let only_ditto = [rule("compress", Origin::UserSetting, anywhere(), &[delegate("macos-ditto"), backend("rust-zip")])];
    let BackendChoice::Delegate { delegate, otherwise, .. } = choose_backend(&create, &only_ditto, &[], None) else { panic!("not delegated") };
    assert_eq!((delegate, chain(&otherwise)), (id("macos-ditto"), vec!["compress"]));
    assert_eq!(chain(&choose_backend(&extract, &only_ditto, &[], None)), ["compress"]);
}

#[test]
fn an_exclusion_travels_unless_it_cannot_apply() {
    let scoped = |scope| excluding(backend("libarchive"), scope);
    let everywhere = scoped(anywhere());
    let for_rar = scoped(BackendRuleScope { format: Some(format(ArchiveContainer::Rar)), ..anywhere() });
    let elsewhere = [
        scoped(BackendRuleScope { platform: Some(On::Gnome), ..anywhere() }),
        scoped(BackendRuleScope { verb: Some(ArchiveVerb::Create), ..anywhere() }),
        scoped(BackendRuleScope { facts: Some(BackendFactsPredicate::CarriesAppleDouble), ..anywhere() }),
    ];
    let mut given = vec![everywhere.clone(), for_rar.clone()];
    given.extend(elsewhere);

    let carried = |choice| match choice {
        BackendChoice::Chain { exclusions, .. } | BackendChoice::Pinned { exclusions, .. } => exclusions,
        BackendChoice::Delegate { .. } => panic!("there is no rule"),
    };
    let unknown = choose_backend(&request(ArchiveVerb::List), &[], &given, None);
    assert_eq!(carried(unknown), [everywhere.clone(), for_rar], "the worker compares the format");
    let known = listed(zip(), ArchiveAppleDoublePresence::None);
    assert_eq!(carried(choose_backend(&request(ArchiveVerb::Test), &[], &given, Some(&known))), [everywhere]);
}
