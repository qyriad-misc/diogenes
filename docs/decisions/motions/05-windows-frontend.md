# Motion 05 — Windows frontend technology

## Question
How is the Windows frontend built? See `docs/research/windows.md`.

## Proposition
**WinUI (Windows App SDK), unpackaged, driven entirely from Rust** through
bindings generated from the Windows App SDK metadata, with the control tree
built in code by the realiser (no XAML compiler, no C#). Classic COM for the
automation object model and shell integration. Rationale: WinUI is what
"a current first-party Windows 11 app" means in 2026, and building the tree in
code is what a runtime realiser does anyway.

## Input from the project owner (2026-12-24)
The owner has no Windows machine in regular use (a dual-boot exists but is
rarely booted). Verification of the Windows frontend will therefore lean on
hosted CI runners far more than on a person looking at it; weigh routes by
how well they can be verified that way.

## Alternatives the opposition may champion
- **Win32 + common controls**, modernised (dark mode, Mica via DWM, per-monitor
  DPI): ships in the OS, excellent Rust bindings, what 7-Zip/NanaZip-style
  tools and much of Explorer still are; virtual list views are trivially fast.
- **System XAML (Windows.UI.Xaml) islands** hosted in a Win32 window: in the
  OS, no redistributable runtime.
- **A hybrid**: Win32 frame + WinUI/XAML islands for the content.
- **A small C#/C++ host** if research shows pure-Rust WinUI is not viable.

## The judge must decide
The toolkit; the binding and deployment strategy (packaged, unpackaged,
self-contained; sparse package for shell integration); the fallback if the
chosen route proves unworkable; and how it will be verified without a Windows
machine in the development sandbox.
