//! What a host can do for a target: the same answer on every machine, for any host
//! (0009 D6). It is what lets the Linux sandbox say what a Windows or macOS host will do.

use diogenes_ui_model::Platform;

use crate::{BUILD_STEPS, BuildCapability, BuildHostOs, BuildHostRequirement, BuildStepAbsence, BuildStepId, BuildStepRow, BuildTargetDescription};

/// How a host gets to a target, step by step, and what will be missing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPlanResolution {
    pub route: BuildRoute,
    /// The steps of this target in their order. On the `Delegated` route, as they go
    /// inside the Linux environment.
    pub steps: Vec<(BuildStepId, BuildStepDisposition)>,
    pub holes: Vec<BuildCapability>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildRoute {
    Native,
    Cross,
    Delegated,
    Unsupported { because: &'static str, nearest: &'static str },
    /// Ruled in 0009 D10, and nobody has written the rows that would answer. Not in the
    /// ruling's enum; it goes when the last platform has its rows.
    NotYetResolved { roadmap_package: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BuildStepDisposition {
    Runs,
    Skipped { loses: BuildCapability, because: &'static str },
    Blocked { because: &'static str, remedy: &'static str },
    /// See [`BuildRoute::NotYetResolved`].
    NotYetResolved { roadmap_package: &'static str },
}

/// What `host` can do for `target`, where the capabilities in `require` may not be missing.
///
/// A host is an operating system and no more, as ruled; whether its *processor* can build
/// for the target's is therefore not something this function can say. See
/// `docs/research/plan-against-accessibility.md`, "What 0009 cannot express".
pub fn resolve_build(host: BuildHostOs, target: &BuildTargetDescription, require: &[BuildCapability]) -> BuildPlanResolution {
    let rows = || BUILD_STEPS.iter().filter(|row| row.applies_to().contains(target));

    if let Some(roadmap_package) = package_that_resolves(target.platform) {
        return BuildPlanResolution {
            route: BuildRoute::NotYetResolved { roadmap_package },
            steps: rows().map(|row| (row.id(), BuildStepDisposition::NotYetResolved { roadmap_package })).collect(),
            holes: Vec::new(),
        };
    }

    let delegates = rows().any(|row| match row {
        BuildStepRow::Declared(step) => matches!(step.when_host_cannot, BuildStepAbsence::Delegates) && !can(host, step.host),
        BuildStepRow::NotYetResolved(_) => false,
    });
    let (route, host) = if delegates { (BuildRoute::Delegated, BuildHostOs::Linux) } else { (BuildRoute::Native, host) };

    let mut holes = Vec::new();
    let steps = rows()
        .map(|row| {
            let disposition = match row {
                BuildStepRow::NotYetResolved(step) => BuildStepDisposition::NotYetResolved { roadmap_package: step.roadmap_package },
                BuildStepRow::Declared(step) => match (step.host, step.when_host_cannot) {
                    (requirement, _) if can(host, requirement) => BuildStepDisposition::Runs,
                    (BuildHostRequirement::AnyHost, _) => BuildStepDisposition::Runs,
                    (BuildHostRequirement::Only { because, .. }, BuildStepAbsence::Fatal { remedy }) => BuildStepDisposition::Blocked { because, remedy },
                    (BuildHostRequirement::Only { because, .. }, BuildStepAbsence::Degrades { loses }) => {
                        holes.push(loses);
                        if require.contains(&loses) {
                            BuildStepDisposition::Blocked { because, remedy: "build on a host that can, or do without what `--require` names" }
                        } else {
                            BuildStepDisposition::Skipped { loses, because }
                        }
                    }
                    // Dealt with above: the host is Linux by now.
                    (BuildHostRequirement::Only { because, .. }, BuildStepAbsence::Delegates) => {
                        BuildStepDisposition::Blocked { because, remedy: "run the build inside a Linux environment" }
                    }
                },
            };
            (row.id(), disposition)
        })
        .collect();

    BuildPlanResolution { route, steps, holes }
}

fn can(host: BuildHostOs, requirement: BuildHostRequirement) -> bool {
    match requirement {
        BuildHostRequirement::AnyHost => true,
        BuildHostRequirement::Only { hosts, .. } => hosts.0.contains(&host),
    }
}

/// The roadmap package that writes a platform's rows, while it has none.
fn package_that_resolves(platform: Platform) -> Option<&'static str> {
    match platform {
        Platform::Kde | Platform::Gnome => None,
        Platform::Macos | Platform::Windows => Some("M9.A"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BuildTargetFile, BuildTargetName};

    fn checked_in(name: &str, text: &str) -> BuildTargetDescription {
        toml::from_str::<BuildTargetFile>(text).unwrap_or_else(|error| panic!("targets/{name}.toml: {error}")).named(BuildTargetName(name.to_owned()))
    }

    fn gnome() -> BuildTargetDescription {
        checked_in("gnome-nix-x86_64", include_str!("../../../targets/gnome-nix-x86_64.toml"))
    }

    fn kde() -> BuildTargetDescription {
        checked_in("kde-nix-x86_64", include_str!("../../../targets/kde-nix-x86_64.toml"))
    }

    /// The snapshot 0009 D6.4 asks for, of the pairs there are.
    #[test]
    fn the_two_linux_targets_resolve_as_ruled_on_each_host() {
        use BuildStepDisposition::{NotYetResolved, Runs};
        use BuildStepId::*;

        let kde_steps = vec![
            (CheckPlans, Runs),
            (CompileProductBinary, Runs),
            (CheckLinkedClosure, Runs),
            (CompileTranslations, NotYetResolved { roadmap_package: "M9.A" }),
            (StageTree, Runs),
            (VerifyByRunning, Runs),
        ];
        let mut gnome_steps = kde_steps.clone();
        gnome_steps.insert(3, (CompileGSettingsSchemas, NotYetResolved { roadmap_package: "M3.D" }));

        for (target, steps) in [(gnome(), gnome_steps), (kde(), kde_steps)] {
            for (host, route) in [
                (BuildHostOs::Linux, BuildRoute::Native),
                (BuildHostOs::Macos, BuildRoute::Delegated),
                (BuildHostOs::Windows, BuildRoute::Delegated),
            ] {
                let resolution = resolve_build(host, &target, &[]);
                assert_eq!(resolution, BuildPlanResolution { route, steps: steps.clone(), holes: vec![] }, "{host:?} → {}", target.name);
            }
        }
    }

    #[test]
    fn a_platform_without_rows_says_who_writes_them() {
        let mut target = kde();
        target.platform = Platform::Macos;
        let resolution = resolve_build(BuildHostOs::Linux, &target, &[]);
        assert_eq!(resolution.route, BuildRoute::NotYetResolved { roadmap_package: "M9.A" });
        assert!(resolution.steps.iter().all(|(_, disposition)| matches!(disposition, BuildStepDisposition::NotYetResolved { .. })));
    }

    #[test]
    fn every_step_has_one_row_and_only_fetching_needs_the_network() {
        let mut seen = std::collections::HashSet::new();
        for row in BUILD_STEPS {
            assert!(seen.insert(row.id()), "{:?} has two rows", row.id());
            if let BuildStepRow::Declared(step) = row {
                assert!(!step.needs_network || step.id == BuildStepId::FetchInputs, "{:?} needs the network (0009 D6.3)", step.id);
            }
        }
        // The enum's last variant counts them.
        assert_eq!(seen.len(), BuildStepId::VerifyByRunning as usize + 1, "a step has no row");
    }

    #[test]
    fn a_target_s_file_may_not_say_what_nobody_reads() {
        let with_a_typo = include_str!("../../../targets/kde-nix-x86_64.toml").replace("provides", "provide");
        let error = toml::from_str::<BuildTargetFile>(&with_a_typo).expect_err("a misspelt key must not be passed over");
        assert!(error.to_string().contains("provide"), "{error}");
    }

    #[test]
    fn the_evidence_on_record_names_targets_that_exist() {
        let file: crate::BuildEvidenceFile = toml::from_str(include_str!("../../../targets/evidence.toml")).expect("targets/evidence.toml");
        for record in file.records {
            assert!([gnome().name, kde().name].contains(&record.target), "{}", record.target);
        }
    }
}
