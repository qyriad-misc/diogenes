//! Regenerates `winui-sys/src/bindings.rs` from the Windows App SDK metadata
//! that `stage-winappsdk` extracted, using the checked-in filter.
//!
//! ```text
//! gen-bindings [--winmd DIR] [--filter FILE] [--output FILE]
//! ```
//!
//! Defaults assume the current directory is `spikes/windows`. The generator is
//! pure Rust and reads `.winmd` on any host, so the bindings are generated on
//! Linux and committed; nothing is generated at build time.

use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let mut winmd = PathBuf::from(".winappsdk/winmd");
    let mut filter = PathBuf::from("winui-sys/winui.filter");
    let mut output = PathBuf::from("winui-sys/src/bindings.rs");

    let mut args = std::env::args().skip(1);
    while let Some(flag) = args.next() {
        let Some(value) = args.next() else {
            eprintln!("gen-bindings: {flag} needs a value");
            return ExitCode::FAILURE;
        };
        match flag.as_str() {
            "--winmd" => winmd = value.into(),
            "--filter" => filter = value.into(),
            "--output" => output = value.into(),
            other => {
                eprintln!("gen-bindings: unknown argument {other:?}");
                return ExitCode::FAILURE;
            }
        }
    }
    if !winmd.join("Microsoft.UI.Xaml.winmd").is_file() {
        eprintln!(
            "gen-bindings: {} has no Microsoft.UI.Xaml.winmd. Run `cargo run -p spike-tools --bin stage-winappsdk` first.",
            winmd.display()
        );
        return ExitCode::FAILURE;
    }

    let changed = windows_bindgen::builder()
        // The SDK's metadata, plus the bundled Windows metadata it refers to
        // (Windows.Foundation, Windows.UI.Color, ...).
        .input(&winmd)
        .input_default()
        .output(&output)
        // Interfaces Rust code implements, as opposed to calls.
        // IApplicationOverrides + IXamlMetadataProvider: the Application subclass
        // every WinUI process needs when there is no XAML compiler.
        .implements([
            "Microsoft.UI.Xaml.IApplicationOverrides",
            "Microsoft.UI.Xaml.Markup.IXamlMetadataProvider",
        ])
        // Application is the one class we derive from (WinRT composition).
        .compose("Microsoft.UI.Xaml.Application")
        // The default ("minimal") style it has to be: windows-bindgen 0.104
        // refuses `compose` together with `full`. Minimal means a class value
        // carries only its constructors and statics; instance members are
        // called on the interface that declares them, after a `cast`.
        .filter_file(&filter)
        .write();
    println!("{}: {}", output.display(), if changed { "updated" } else { "already current" });
    ExitCode::SUCCESS
}
