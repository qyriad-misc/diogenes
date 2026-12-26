# Brief 27, for: a sheet, on a progress window that is that job's alone

**Position.** On macOS a windowless job's question should be an ordinary `NSAlert` sheet, begun with the one documented call that does not stop the app, on a progress window holding only that job's row. The other jobs keep their rows, Cancel buttons and windows, and the person's keyboard stays where it was. I keep the strawman's form and tighten six points, one of which (Quit) breaks every sheet-based answer, and the document sheets already ruled, if nobody handles it.

Nothing here was run on a Mac. Where I rely on something undocumented I say so and give the fallback.

## What I changed, and why

| Strawman | Here | Why |
|---|---|---|
| The row moves out and "goes back" when answered | If the job is alone in the common window, that window **becomes** its own and nothing moves. Otherwise the row moves once and stays until the job ends | with ten conflicts, a row would hop twenty times |
| "Becomes key … is accepted" | If our app is active and another window was key, that window is made key again **in the same turn** | `0027` item 4.5 says "not asking for the focus". Accepting the theft contradicts it |
| Several jobs asking: not said | One sheet comes up by itself at a time. Any other asking job says "Waiting for an answer" in its row at once, with "Answer…" | Apple: "you never want to display more than one alert at the same time" ([modality](https://developer.apple.com/design/human-interface-guidelines/modality)) |
| Escape may be uncatchable; then "Later" | A documented way to catch it is named. "Later" stays as the fallback | below |
| `ApplicationModal` as the enum's other value | dropped; the override is *when* the sheet comes | `runModal` is what `0027` rules out. The plan should not offer it here |
| – | `preventsApplicationTerminationWhenModal = false` on these alerts | otherwise ⌘Q is refused without asking us |

## The case

**1. It is the only documented form that meets the ruling.** `NSAlert` has two ways to be shown ([`NSAlert`](https://developer.apple.com/documentation/appkit/nsalert)). `runModal` leaves the app deaf to every other window ([`runModal(for:)`](https://developer.apple.com/documentation/appkit/nsapplication/runmodal(for:))). With a sheet, "the runloop does not enter any special mode" ([`beginSheet`](https://developer.apple.com/documentation/appkit/nswindow/beginsheet(_:completionhandler:))). Apple also describes the behaviour we want: "Let people interact with other app windows without first dismissing a sheet" ([sheets](https://developer.apple.com/design/human-interface-guidelines/sheets)).

**2. A sheet blocks its parent, so the parent must contain nothing else.** The motion shows that a sheet on the common window locks every job's Cancel. The fault is in the parent, not in the sheet. A sheet means "this window waits for you". One job per asking window makes that exactly true.

**3. The parent says which job asks.** Our alert for a taken name reads "Something named “{name}” is already there", and the one for a failed entry "There is a problem with “{entry}”" (`diogenes-idiom-macos/src/standard.rs`). **Neither names the archive.** Shown alone, with two extractions running, neither says whose question it is. A window titled *Extracting “backup.zip”* does. AppKit gives a sheet no title of its own ("The sheet's window never displays a title", `beginSheet`).

**4. The plan stops lying.** All three alerts say `presented: Sheet`, while a comment says that they are sometimes something else. Here `Sheet` is always true and only the parent differs, so `MacosPresentation` needs no third value. There is one path for putting an alert, taking it down and handling Escape, with or without a document window.

**5. The rivals each give something up.**
- *A sheet on the common window* breaks `0027` item 4.2 for every other job.
- *App-modal* stops the document windows. If the app is inactive the panel "is not brought to the front" and a *critical* attention request is made automatically ([`requestUserAttention`](https://developer.apple.com/documentation/appkit/nsapplication/requestuserattention(_:))), so the Dock icon bounces "until either the app becomes active or the request is canceled" ([critical](https://developer.apple.com/documentation/appkit/nsapplication/requestuserattentiontype/criticalrequest)). That is both easy to miss and a nuisance.
- *The alert's `window`, ordered front by hand.* Apple documents that property for dismissing a sheet ([`window`](https://developer.apple.com/documentation/appkit/nsalert/window)). What the buttons do when neither `runModal` nor `beginSheetModal` is running is not described. A spike could show that it works on one release, not that it is supported.
- *A window of ours with standard controls* is not custom drawing. But icon, button order, spacing and the alert's accessibility role would be ours to copy and keep copying. `VISION.md` wants the toolkit to be "the source of every behaviour users expect without knowing they expect it".

## The design

```rust
// diogenes-plan/src/macos.rs
pub struct MacosJobQuestionsPlan {
    pub name_taken: MacosNameTakenPlan,
    pub password: MacosJobPasswordPlan,
    pub entry_failed: MacosEntryFailedPlan,
    /// Where they are put when no window has the job's document. Still sheets.
    pub without_window: MacosAskingProgressWindowPlan,
}

/// A progress window with one job's row and nothing else, so that a sheet on it
/// keeps nobody from another job.
pub struct MacosAskingProgressWindowPlan {
    /// "{activity} “{archive}”": the alert itself does not say whose question it is.
    pub title: PlanLabel,
    pub arrives: MacosQuestionArrival,
    /// `None`: the Dock says nothing.
    pub attention: Option<MacosAttentionRequest>,
    pub because: Because, // rule macos.job.question-on-its-own-progress-window
}

pub enum MacosQuestionArrival {
    /// At once. A window of ours that was key is made key again in the same turn.
    AtOnceKeyboardGivenBack,
    /// At once if the app is inactive or none of its windows is key; else in the row, behind "Answer…".
    AtOnceUnlessTyping,
    /// Always in the row, until "Answer…".
    WhenAskedFor,
}
pub enum MacosAttentionRequest { Informational, Critical }

// diogenes-realise-macos/src/job/progress_windows.rs: which row is where
enum MacosProgressWindowKind { Common, OfOneJob(JobId) }
```

1. **Placing.** When a question without a document window is put, its job gets an `OfOneJob` window. If the job is the common window's only row, that window is retitled and later jobs get a new common one. The window is shown with `orderFrontRegardless`, which works "even if its application isn't active, without changing either the key window or the main window" ([Apple](https://developer.apple.com/documentation/appkit/nswindow/orderfrontregardless())). The rules of `0027` item 4.4 (no close button, a failed end stays) hold for each window.
2. **Keyboard.** The two cases differ:
   - *App inactive.* Apps "normally receive events from the keyboard and mouse only when they are in the foreground" ([Event Architecture](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/EventOverview/EventArchitecture/EventArchitecture.html)). We never activate, so a sheet that is key *within our app* takes nobody's typing.
   - *App active, another window key.* `beginSheet` "returns control to the caller". The realiser then calls `makeKey()` on the former window, before the main thread dispatches another event. That AppKit does not make the sheet key again when its animation ends is **not documented**; the spike decides. If it does, the plan's value becomes `AtOnceUnlessTyping`.
   - After "Answer…" the sheet keeps the keyboard, because the person asked for it.
3. **Several questions.** A job's second kind queues on the same window, which is AppKit's own behaviour. Between jobs, one sheet comes by itself and the next follows when it is answered or left. An unanswered sheet holds nobody hostage: any other job is one click ("Answer…") from its own. At most four jobs run at once by default (`0008` §3), so there are at most four such windows.
4. **Stopping.** Other jobs: Cancel in their rows, always reachable. This job: "Stop" where the alert has it (a failed entry), otherwise Escape and then the row's Cancel, as `0028` item 9.2 allows.
5. **Escape.** `NSEvent.addLocalMonitorForEvents` receives events "prior to their dispatch", with a documented exception only for nested tracking loops such as menus ([Apple](https://developer.apple.com/documentation/appkit/nsevent/addlocalmonitorforevents(matching:handler:))). While such a sheet is up, the monitor takes Escape and ⌘. whose window is the alert's, swallows them, calls `endSheet(_:returnCode:)` and dispatches `JobQuestionSetAside`. Neither of the two alerts has a text field, so no input method competes for the key.
   *Fallback:* a fourth button "Later" with the key equivalent Escape. `NSAlert` takes more than three buttons and lets us assign their keys ([`addButton`](https://developer.apple.com/documentation/appkit/nsalert/addbutton(withtitle:))). That exceeds the guidelines' "up to three buttons", and amends `0028` item 4's fallback ("does nothing") and item 9.5. It never becomes "Skip".
6. **Attention.** One `informationalRequest`: the icon bounces "for one second" ([Apple](https://developer.apple.com/documentation/appkit/nsapplication/requestuserattentiontype/informationalrequest)). It has no effect if we are active, and is cancelled when nothing waits any more.
7. **Staying visible.** The alert's window is an `NSPanel`, and those hide on deactivation by default. The realiser sets `hidesOnDeactivate = false`.
8. **Quit.** "Usually, application termination is prevented when a modal window or sheet is open, **without consulting the application delegate**" ([`preventsApplicationTerminationWhenModal`](https://developer.apple.com/documentation/appkit/nswindow/preventsapplicationterminationwhenmodal)). So by default an open job question would make ⌘Q and logout fail, and `0027` item 5's "Stop and Quit" would never be reached. We set it to `false` on every job alert, **including those on document windows**. M8.Mac-d needs this whatever the ruling here.

**`0027` item 4.5** gains: "On macOS its parent is a progress window with that job alone; the first question comes at once, and others say so in their rows."

**`0030`'s alert stays app-modal.** It has one button, belongs to no job, and answers a gesture just made. A progress window for it would be "pretending to be a job", which `0030` rejected. The cost is conceded: until "OK", our other windows do not respond.

### Checked with a toy

I wrote items 1 and 3 as a small Rust state machine and ran a million random steps (start, ask, answer, leave, "Answer…", end). It held that a sheet is only ever on a one-job window, that no row moves more than once, and that at most one sheet is up uninvited. It says nothing about AppKit. (`/tmp/claude-0/s/696068242576/scratchpad/litigation/27for/placement.rs`)

## Worked examples

**A. "Extract Here" on `a.zip` and `b.zip`; the person types in Mail; `b.zip` meets a taken `report.txt`.**

| | What happens |
|---|---|
| **macOS** | The Activity window has two rows. `b.zip`'s moves to a window *Extracting “b.zip”*, in front and not active, with the alert as its sheet. The Dock icon bounces once. Mail keeps the keyboard. `a.zip` runs on, and its Cancel works. "Keep Both" ends the sheet and the row goes on in its window |
| **GNOME** | `AdwAlertDialog` without a parent, a window of its own; "Cancel" there stops the job |
| **KDE** | KIO's rename dialog without a parent; Plasma's job view or KDE's window has the job |
| **Windows** | A prompt frame without an owner; the job's row is in the `ProgressFrame` |

If `a.zip` then meets a locked entry, its row says "Waiting for an answer" with "Answer…". Its sheet comes when `b.zip`'s is answered or left, or at once on that click.

**B. A window is closed during an extraction that then needs a password, while the person types in the window of another archive.**

| | What happens |
|---|---|
| **macOS** | The only row's window becomes *Extracting “locked.zip”* and the sheet appears. The document window is key again before the next key event, so the typing goes on where it was. A click in the sheet gives it the keyboard; "Unlock" is disabled while the field is empty. Escape there is "Keep Locked", by its button. ⌘Q reaches `applicationShouldTerminate:` and asks once |
| **GNOME** | The job is in the popover of the other window (`0027` amendment 10); the dialog is a window without a parent |
| **KDE** | The password dialog without a parent |
| **Windows** | The `ProgressFrame` and a prompt frame without an owner |

What the four share is what `0027` wanted: seen, nothing else stopped, no focus asked for. On macOS a parentless alert is app-modal, so copying the shape would lose the purpose. `VISION.md` puts idiom in the adapter.

## What it costs

- **More than one progress window** when several jobs ask, and a row that moves once. The common case, one job, has neither.
- **Two steps to stop a job from the taken-name alert**, Escape and then Cancel, and nothing in the alert mentions Escape. That comes from `0028`, not from this form. It is the weakest point: Apple wants "an obvious way to dismiss a modal view" (modality) and a Cancel button beside a destructive one ([alerts](https://developer.apple.com/design/human-interface-guidelines/alerts)). If the judge finds it too hidden, showing "Later" always is one more button in the plan and leaves the form untouched.
- **A second job's question does not pop up** while a first is open. Its row says so.
- **A placement table** in the realiser, which a single window would not need.

## Objections

- *"A sheet belongs to a document."* It belongs to the window whose task it is about. The guidelines speak of "a scoped task that's closely related to their current context", and this window's whole content is that task.
- *"The sheet covers the very row it is about."* It may, in a window 400 points wide. The title carries the name. If the spike shows the title covered too, the archive goes into the alert's informative text.
- *"Giving the keyboard back is a trick."* It is two public calls in one turn. If it fails, `AtOnceUnlessTyping` never takes the keyboard at all, at the price of a less prominent question.
- *"The alert's own window is simpler if a spike passes."* It would still not say which archive asks, it would need its own path beside document sheets, and it would rest on behaviour Apple does not describe.

## The spike, before M8.Mac-d

On `macos-latest` (macOS 26; it says nothing about 27), each with a screenshot and a log of key and main windows:

| Shows | If it fails |
|---|---|
| App inactive, TextEdit in front and typed into: window and sheet visible, all text in TextEdit | `WhenAskedFor` plus the attention request |
| App active, a text field typed into while the sheet arrives: all text in the field, also after the animation | `AtOnceUnlessTyping` |
| Escape and ⌘. end the sheet, the completion handler runs once, "Skip" is not pressed; VoiceOver's way out | the "Later" button |
| A second progress window's Cancel works while the sheet is up | the form is refuted; reopen the motion |
| ⌘Q with the sheet up reaches the delegate | take the sheets down before terminating |
| The title is readable above the sheet | the archive's name in the informative text |
| In passing: what Finder shows for a taken name while another copy runs | recorded in `macos.md` §9.3 |

Every failure but one has a fallback inside this design, and that one is behaviour Apple's guidelines describe outright.
