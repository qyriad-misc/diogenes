//! How a toolchain probe that found nothing says so (0009 D3).

use std::fmt;

/// One probe that failed. When all fail, the error lists them all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolchainProbeFailure {
    pub probe: &'static str,
    pub looked_for: String,
    pub reason: String,
    pub remedy: String,
}

impl fmt::Display for ToolchainProbeFailure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "probe:      {}", self.probe)?;
        writeln!(f, "looked for: {}", self.looked_for)?;
        writeln!(f, "reason:     {}", self.reason)?;
        write!(f, "remedy:     {}", self.remedy)
    }
}

/// Whether this process runs inside the Nix dev shell, the only thing a `NixClosure`
/// input can be satisfied from.
pub fn probe_nix_devshell() -> Result<(), ToolchainProbeFailure> {
    match std::env::var("DIOGENES_DEVSHELL") {
        Ok(value) if value == "1" => Ok(()),
        _ => Err(ToolchainProbeFailure {
            probe: "Nix dev shell",
            looked_for: "DIOGENES_DEVSHELL=1 in the environment, which nix/devshell.nix sets".to_owned(),
            reason: "it is not set, so GTK, Qt and KDE Frameworks as flake.lock pins them are not here".to_owned(),
            remedy: "run the same command inside the shell: nix develop --command cargo xtask …".to_owned(),
        }),
    }
}
