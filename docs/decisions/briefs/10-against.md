# Motion 10, against: offer the drag, answer queries off the UI thread, and say what a portal file is

**Summary.** The proposition withholds drag-out because "lazy drag-out cannot be done correctly there", and I ran it: a drag whose files did not exist until 44 seconds after the mouse button was released landed correctly in Files 51.1. Its other two weak clauses are silences that fail in use: a gio D-Bus object registered the ordinary way is answered on the UI thread, which 0003 D8.1 forbids for bulk reads, and "runs correctly with portals" is untrue of 0008's staging directory on a portal-granted file. I champion a synthesis: **keep the proposition's plan-built widgets, `GAction`s, custom models, `GSettings` and floor; replace its drag, D-Bus and sandbox clauses with the three designs below.**

## What the proposition gets right

I concede these, so the judge can spend no time on them.

- **Widgets built in Rust from `GnomePlan`.** Under 0001 D3–D4 the plan is the description, and a `.ui` file would only be a second encoding of it. I do not champion emitted `.ui`.
- **Custom `GListModel` and `GtkSelectionModel`.** 0003 "Consequences" already bans the stock sort, filter and multi-selection models for the main collection. I found nothing that justifies reopening it.
- **`GAction`, `GMenuModel`, `GSettings`, and gio rather than `zbus`.** One connection means one bus name and one object tree.
- **The GNOME 51 floor.** 0009 D5.3 makes a Linux floor the `[runtime]` of the `-flatpak` target, which D5.1 pins to `org.gnome.Sdk//51`. Adoption also favours it more than our research says: `gnome.md` §0 records 59 Flathub apps on runtime 51, but <https://flathub.org/api/v2/runtimes> answered 598 today, against 417 on 50.
- **A promised-file drag in the Finder or Explorer sense is impossible.** Wayland never tells the source where the drop landed (<https://gitlab.freedesktop.org/wayland/wayland-protocols/-/issues/89>). My design does not pretend otherwise.

## 1. Drag-out works; the proposition rejects it on an untested premise

`gnome.md` §1.5 lists as unknown "whether a drag can be kept alive while a slow `write_mime_type_async` completes", and asks for an experiment against Nautilus 51. The proposition turned that unknown into "cannot".

**Verified by experiment, 2026-12-25.** GTK 4.24.1 and gtk4-rs 0.11.5 from the dev shell; Nautilus 51.1 from the same nixpkgs revision; `tools/headless-run --desktop gnome` (sway), with a `zwlr_virtual_pointer_v1` client as the mouse. The source offers a `GdkContentProvider` subclass advertising `GdkFileList`. On the first request it starts one background job that sleeps and then writes two files. Every request awaits that job and then serialises the list.

| Run | Button released | Files exist | Result |
|---|---|---|---|
| job takes 5 s | 13.8 s | 17.9 s | both files copied into the Files folder |
| job takes 45 s | 13.8 s | 57.8 s | both files copied into the Files folder |
| hover over Files, return, release at the source | cancelled at 16.3 s | 16.9 s | nothing dropped; the late write fails with a broken pipe, harmlessly |

A 50 ms timer in the source, set to report any gap over 250 ms, reported none. The probe is in `/tmp/claude-0/s/696068242576/scratchpad/litigation/10-against/dnd/` (`run.sh 45 drop`).

The source code explains the result. If the data has not arrived at drop time, `GtkDropTarget` marks itself `dropping` and completes the drop when loading finishes (`gtk_drop_target_load_done`, <https://gitlab.gnome.org/GNOME/gtk/-/blob/gtk-4-24/gtk/gtkdroptarget.c>).

**Limits.** The compositor was sway, not Mutter. Nautilus ran under a mapped non-root uid. Neither side was in Flatpak, and the format exercised was `text/uri-list`, not the FileTransfer portal. That portal needs files that exist (`gnome.md` §1.5), and in this design they do by the time the list is serialised.

**The real cost is hover, and it is bounded.** Files preloads on hover (`nautilus-list-base.c`, two `gtk_drop_target_set_preload (…, TRUE)` calls: <https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-list-base.c>). Crossing a Files window therefore starts an extraction. The probe saw two requests in one hover, so a naive provider would extract twice. The answer is one staging job per drag, cancelled with the drag, writing only to our own cache. A wrong hover wastes some disk writes. It does not put a wrong file anywhere.

**The proposition is also inconsistent.** It offers "copy/paste of extracted files". That needs the same staging directory, the same file list and the same clean-up. It accepts the whole cost for Ctrl+C and refuses the gesture that shares it.

### The design

The policy is plan content with a reason, so it can be overridden (0001 D5). The definition already has the declaration (0002's `drag_out`) and the store already has the origin (0012's `RequestOrigin::DragAndDrop`).

```rust
// diogenes-plan, module gnome
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeEntryTransferPolicy {
    /// Extract into our cache when a destination first asks; every request awaits that one job.
    StageOnFirstRequest { refuse_above_bytes: Option<u64> },
    NotOffered,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GnomeEntryTransferPlan {
    pub drag: GnomeEntryTransferPolicy,
    pub clipboard: GnomeEntryTransferPolicy,
    pub because: Because,
}

// diogenes-realise-gnome/src/collection/staged_transfer.rs
/// One per drag or copy. Serves both `GtkDragSource` and `GdkClipboard`.
#[derive(Debug, Default)]
pub struct GnomeStagedFilesProvider { /* the SelectionRef, StoreHandle, OnceCell<StagedTransfer> */ }

impl ContentProviderImpl for GnomeStagedFilesProvider {
    fn formats(&self) -> gdk::ContentFormats {
        gdk::ContentFormats::for_type(gdk::FileList::static_type()).union_serialize_mime_types()
    }
    fn write_mime_type_future(&self, mime: &str, stream: &gio::OutputStream, priority: glib::Priority)
        -> Pin<Box<dyn Future<Output = Result<(), glib::Error>> + 'static>>
    {
        let transfer = self.start_or_join();   // an ordinary extract job, visible in the job view
        let (mime, stream) = (mime.to_owned(), stream.clone());
        Box::pin(async move {
            let files = transfer.staged_files().await?;
            gdk::content_serialize_future(&stream, &mime, &files.to_value(), priority).await
        })
    }
}
```

Four rules go with it.

1. **Offer `COPY` only.** Files prefers `MOVE` when the source is deletable and on the same filesystem (`nautilus_dnd_get_preferred_action`, <https://gitlab.gnome.org/GNOME/nautilus/-/blob/main/src/nautilus-dnd.c>).
2. **Stage in `$XDG_CACHE_HOME`, never `/tmp`.** Flatpak maps the cache to `~/.var/app/$FLATPAK_ID/cache`, a real host path, while the host's `/tmp` must be requested explicitly (<https://docs.flatpak.org/en/latest/sandbox-permissions.html>).
3. **Do not delete at `dnd-finished`.** It arrived about a millisecond after the list was delivered, and Files starts its copy from that list. Clean up on quit and at next launch, under 0008's journal.
4. **Above the limit, refuse at `prepare`** with a toast whose button is "Extract To…". Start with a provisional 1 GiB. The limit guards the cache disk and the double write; it is not a correctness limit.

"Extract To…" remains the first-class route. The drag is the additional one.

### Failure scenario A: GNOME, one photo to a folder

The user has `holiday.zip` beside a Files window and drags one 4 MB photo across. Under the proposition nothing happens; they must open a folder chooser and navigate to a folder already on their screen. Under mine the photo lands. File Roller's drag-out has been broken since 2018 (<https://gitlab.gnome.org/GNOME/file-roller/-/issues/4>). Matching that defect does not make us the better GNOME citizen, and VISION.md asks for one correct in "every corner a long-time user of that platform would poke at".

CLAUDE.md does allow "a recorded limitation" when the native route is hard. This route is native, it is short, and it ran.

## 2. gio is right, but registering the obvious way answers on the UI thread

The proposition exports queries "with `gio`'s D-Bus on the application's own connection" and says nothing about threads. gio's rule is that callbacks run in the thread-default main context of the thread that *registered* the object (<https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gdbusconnection.c>). The natural hook, `GApplication::dbus_register`, runs on the UI thread.

I registered one interface twice on the application's own connection and called both:

```
/ui          registered on UI thread; handled on "main"; is UI thread: true
/automation  registered on automation thread; handled on "automation"; is UI thread: false
```

0003 D8.1 rules that bulk reads from D-Bus "use the publication and never reach the UI thread". The proposition's wording permits, and its default produces, a violation. The fix needs no second connection and no `zbus`:

```rust
// diogenes-realise-gnome/src/automation/endpoint.rs
/// Owns a thread with its own `GMainContext`. Holds a `StoreInbox`, never a `StoreHandle`,
/// so a handler has nothing on the UI thread to touch.
#[derive(Debug)]
pub struct GnomeAutomationEndpoint { /* join handle, main loop, registration ids */ }

impl GnomeAutomationEndpoint {
    /// Called from `ApplicationImpl::dbus_register`. Returns only once the object is registered,
    /// because GApplication requests the bus name straight after that hook, and a caller that
    /// activated us by name must find the interface there.
    pub fn export(connection: &gio::DBusConnection, object_path: &str,
                  interface: &'static GnomeAutomationInterfacePlan, inbox: StoreInbox)
        -> Result<Self, GnomeAutomationExportError>;
}
```

The ordering is in <https://gitlab.gnome.org/GNOME/glib/-/blob/main/gio/gapplicationimpl-dbus.c>: `dbus_register`, then `RequestName`.

The free `org.gtk.Actions` surface should also be described for what it is. A remote `Activate` is a click by another route: it becomes `Intent::ActionInvoked`, so it may open a dialog. It is UI scripting. The unattended automation surface is the designed interface alone.

### Failure scenario B: GNOME, a script lists a large archive

A backup script asks for the entries of a million-entry archive while the user is scrolling it. Registered from `dbus_register`, the reply is built on the UI thread and the scroll stops for as long as that takes. With the endpoint above, the handler clones an `Arc` from `StoreInbox::publication` and builds the reply on its own thread. Replies should be paged as well, since one message holding every entry has no useful bound.

## 3. "Correct with portals" hides a collision with 0008

Host access is the right default, and I concede it. With it, the file chooser hands back the real path: the portal registers documents `AS_NEEDED_BY_APP` and skips those the app can already reach (<https://github.com/flatpak/xdg-desktop-portal/blob/main/desktop-portal/xdp-documents.c>).

`--filesystem=host` does not cover everything, though. Flatpak excludes `/tmp`, `/root` and other apps' `~/.var/app` unless they are named. A user may also revoke the permission. In those cases the app holds `…/doc/<id>/report.zip`, a FUSE view of one file.

0008 §5 stages in a **directory** beside the destination. On a single-file document the portal refuses `mkdir` with `EPERM`: `xdp_fuse_mkdir` requires a directory document. It does allow creating a **temporary file** beside the document and renaming it over the original (`xdp_fuse_create`, `xdp_fuse_rename`: <https://github.com/flatpak/xdg-desktop-portal/blob/main/document-portal/document-portal-fuse.c>). I read this in source and did not run it.

### Failure scenario C: GNOME Flatpak, adding a file to `/tmp/report.zip`

The user picks the archive in the file dialog and adds a file. The staging `mkdir` fails. 0008's only stated answer to "staging impossible" is `InPlaceBestEffort`, where "**G1 does not hold**". So the add either fails or gives up crash safety on the user's only copy, although the portal supports an atomic replacement.

**This motion forces a small amendment to 0008**, and the ruling should say so: `WholeArchive` may stage as a sibling *file* where a sibling directory is refused. The frontend side is a fact, not a guess at each call site:

```rust
// diogenes-realise-gnome/src/sandbox.rs, reported to the store when a document opens
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GnomeDocumentReach {
    /// The archive's own folder is usable: Extract Here, sibling volumes, directory staging.
    FolderReachable,
    /// One file through the document portal: replace it atomically, but know nothing beside it.
    SingleFileGrant,
}
```

Under 0001 D4.3 it enters the interface as a declared `Observable<bool>`. With `SingleFileGrant`, "Extract Here" gives way to "Extract To…", whose folder chooser obtains the missing grant. A missing `.z01` is reported as "not shared with this app", not "missing".

## What I ask the judge to rule

1. **Widgets, actions, collection, settings, floor:** as proposed.
2. **Entry transfer:** drag and clipboard share `GnomeStagedFilesProvider`; `COPY` only; one job per transfer; cache staging; an overridable size limit in the plan. Check it again under Mutter, and from inside Flatpak. **If the Flatpak run fails, that target's plan says `NotOffered`, with the run as its citation.**
3. **Designed D-Bus interface:** gio, on the application's connection, registered from an automation thread that holds only a `StoreInbox`. `xtask verify gnome` asserts that a query is not handled on the UI thread.
4. **Sandbox:** host access by default, `GnomeDocumentReach` for everything outside it, and the 0008 amendment above. The worker stays in the same sandbox, as proposed.
5. **Static artifacts from the idiom crate:** `.desktop`, AppStream metainfo, D-Bus `.service`, introspection XML, GSettings schema. No `.ui`, `.blp` or menu XML.

## The strongest objections to my side

- **"Hovering should not extract."** It is waste, and I would prefer it did not happen. But it is cancellable, it goes to our cache, and it is capped. Losing the gesture altogether costs the user more.
- **"After the drop, Files shows nothing until the job ends."** True. Our window's job view shows progress and a cancel button, and the plan should raise it for transfers.
- **"sway is not GNOME."** Correct, which is why item 2 has a stated fallback. The evidence is still a completed drop onto the real Files; the proposition has no run showing a failure.
