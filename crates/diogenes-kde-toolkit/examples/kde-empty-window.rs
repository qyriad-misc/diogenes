//! An empty KDE main window: what `KXmlGuiWindow` provides on its own,
//! before an application puts anything in it. No archiver code, no plan and
//! no `.rc` file; every menu seen is KDE's.
//!
//! ```sh
//! nix develop -c cargo build -p diogenes-kde-toolkit --example kde-empty-window
//! tools/headless-run --desktop kde --screenshot window.png --a11y-dump a11y.txt \
//!     --dbus-dump dbus.txt -- target/debug/examples/kde-empty-window
//! ```

use std::process::ExitCode;

#[cfg(target_os = "linux")]
fn main() -> ExitCode {
    match linux::run() {
        Ok(status) => status,
        Err(error) => {
            eprintln!("kde-empty-window: {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn main() -> ExitCode {
    eprintln!("kde-empty-window shows a KDE window and runs on Linux only.");
    ExitCode::from(2)
}

#[cfg(target_os = "linux")]
mod linux {
    use std::error::Error;
    use std::process::ExitCode;

    use diogenes_kde_toolkit::{
        KdeApplication, KdeApplicationIdentity, KdeBusHandlers, KdeInstancePolicy, KdeRuntimeVersions,
        KdeStandardWindowOptions, KdeWidgetMethods, KdeXmlGuiWindowMethods, new_xml_gui_window,
    };

    pub fn run() -> Result<ExitCode, Box<dyn Error>> {
        println!("{:?}", KdeRuntimeVersions::read());

        let identity = KdeApplicationIdentity {
            component_name: "kde-empty-window",
            translation_domain: "kde-empty-window",
            display_name: "Empty Window",
            version: "0.0.0",
            short_description: "What a KDE main window is before anything is in it",
            licence: "EUPL-1.2",
            copyright: "",
            homepage: "",
            authors: &[],
            organization_domain: "example.org",
            desktop_file_name: "org.example.kde-empty-window",
            bug_address: "https://example.org/bugs",
        };
        let application = KdeApplication::new(identity, std::env::args_os())?;
        let ui = application.ui();

        let name = application.register_on_bus(
            KdeInstancePolicy::Unique,
            KdeBusHandlers {
                activated: Box::new(|_ui, activation| println!("activated: {activation:?}")),
                open_requested: Box::new(|_ui, urls| println!("asked to open: {urls:?}")),
            },
        )?;
        println!("on the session bus as {}", name.0);

        let window = new_xml_gui_window(ui);
        window.setup_gui(ui, KdeStandardWindowOptions::DEFAULT, "kde-empty-windowui.rc")?;
        window.resize(ui, 800, 500)?;
        window.show(ui)?;

        Ok(application.run())
    }
}
