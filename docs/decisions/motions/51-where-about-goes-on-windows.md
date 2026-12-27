# Motion 51 — Where is About on Windows?

Due before: M8.Win-e

(Raised by M3.F, `0045` amendment 35: "For whoever confirms these", and by reader A of the second reading of M3. Ruled by nobody. **Held.** Facts read on 2026-12-27.)

## Question
*Somebody wants to know which version they have. On Windows 11 they open Settings and scroll down. Ours has nothing there, and "About Diogenes" in the "…" menu, with a window of its own. Which is right?*

It needs lasting shape for one platform: M8.Win-e builds the frame, or does not.

## What the code does today (read; there is no Windows frontend)
- The action `about` has the effect `WindowsActionEffect::ShowAbout`, "the About frame, from the app's declared identity" (`crates/diogenes-plan/src/windows.rs:265`). It is in the overflow after "Settings", and in the classic menu bar under Help (`plans/windows/outline.txt`).
- `WindowsSettingsPlan` (`windows.rs:1500`) is one frame with one column of cards. It has no node for About. Nor has the plan one for what the About frame holds.
- Three settings today, so the whole page fits without scrolling (inferred).

## What has been ruled
- **`0005` D6.3**: "**Settings and About**: a `WindowsFrame` with one `WholeClient` island." It gives no reason of idiom for the second.
- **`0005` D3 and its section on identity**: About is where the app says that it fell back to classic chrome, and "which features are off and why". So About is read when something is *wrong*.
- **`0002` D6**: `Presentable::About` is "The facts about the app, as the platform shows them" (`crates/diogenes-ui-model/src/action.rs`). The definition needs no change whatever is ruled.
- **`0045` amendment 33**: settings are one column, taken at once. **`0019` D9** has the owner's word on credits, which About shows.
- The owner has said nothing of where it is.

## What the platform does

**The guideline is plain.** Microsoft, [guidelines for app settings](https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings), "About section": "We recommend placing an **About** section at the bottom of your settings page using a `SettingsExpander`. The collapsed header row should show your app name, icon, and version number." Opened, it can have links to the repository and to report a bug, dependencies, and legal information.
The same page counts "app version, or copyright info" among what belongs on a settings page, as it "isn't accessed very often". For an app with a command bar it wants the way to *Settings* as "one of the last items in the "More" overflow menu", and names none to About.

| First-party app | Where About is | Source |
|---|---|---|
| **Notepad** | in Settings, at the bottom: "About this app". Its Help menu, which had "About Notepad", is gone | accounts: [the steps](https://code2care.org/windows-11/know-version-of-notepad-app-on-windows-11/), [Thurrott, 2021](https://www.thurrott.com/windows/windows-11/260092/hands-on-with-the-redesigned-notepad-for-windows-11) |
| **Calculator** | in Settings, under the heading About, an expander with the version | read: [Settings.xaml](https://github.com/microsoft/calculator/blob/main/src/Calculator/Views/Settings.xaml#L112), `main` |
| **WinUI Gallery** | in Settings, the last section, an expander with icon, copyright and version | read: [SettingsPage.xaml](https://github.com/microsoft/WinUI-Gallery/blob/main/WinUIGallery/Pages/SettingsPage.xaml#L107), `main` |
| **Terminal** | **a dialog of its own**, from "About" in the menu beside the tabs, with a version that can be selected and copied | read: [AboutDialog.xaml](https://github.com/microsoft/terminal/blob/main/src/cascadia/TerminalApp/AboutDialog.xaml), [TerminalPage.cpp](https://github.com/microsoft/terminal/blob/main/src/cascadia/TerminalApp/TerminalPage.cpp#L1097), `main` |
| **Photos** | in Settings, by a search engine's summary only: **not verified** | – |
| **File Explorer** | **not verified**; nothing found | – |

So the guideline and most apps say Settings, and one first-party app does what `0005` ruled.

## The options
**(a) A frame of its own**, as ruled. *Gives* one way in both chromes, and a place that is easy to name to somebody on the telephone: "open the menu, About". *Against:* it is what the guideline does not say, and the look of older Windows programs.

**(b) A section at the bottom of Settings, and no command.** `WindowsSettingsPlan` gains `about: WindowsAboutSectionPlan`; `ShowAbout` and the frame go. *Gives* Notepad's way, one frame fewer to build. *Against:* the definition offers an action, and `0005` D5 wants every action that Windows offers in the classic menu bar. An app without settings would have no About.

**(c) The section, and the command leads to it.** "About Diogenes" stays where it is and opens Settings, scrolled to the section, which is open. *Gives* both habits for one surface. *Against:* two ways to one thing in one menu, one below the other; and with three settings there is nothing to scroll, so the second item seems to do what the first did.

## Proposition (a strawman, written to be attacked)
**Option (c).** About is the last section of the settings page: a header with the app's icon, name and version, and below it, when opened, the links, the licences, the credits, and what is switched off and why. `ShowAbout` opens the Settings frame there with the section open and the keyboard on it. There is no About frame. The version can be selected and copied. `0005` D6.3 is amended by its three words "and About".

## What a ruling must decide
1. (a), (b) or (c); if (b), what becomes of the action and of the classic menu bar's "About Diogenes".
2. Whether "About Diogenes" stays in the overflow, or only in the classic menu bar.
3. What the plan has for it: the facts shown, their order, what is open at first.
4. **What is shown when the island cannot be made.** Settings and About are both islands, and classic chrome never loads the runtime: where does `0005`'s "say so in … About" stand then?
5. What an app without settings has.

## Things the advocates should weigh
- `SettingsExpander` is a control of the Community Toolkit in C#. Our cards are made of stock parts already (`windows.rs:1552`); an expander would be another. Whether WinUI's own `Expander` does was not looked into.
- Who opens About? Whoever reports a fault. What is quickest to say to them?

## Meanwhile
The plan says a frame, and nothing is built.

## Not checked
No Windows was at hand. Photos and File Explorer were not established; a look at each on the hosted runner, if it has them, would take minutes.
