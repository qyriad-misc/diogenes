# Motion 04 — KDE frontend technology

## Question
How is the KDE frontend built? See `docs/research/kde.md`.

## Proposition
**QtWidgets + KXmlGui, driven from Rust through a small, generic,
app-independent C++ shim with a C ABI.** The shim exposes what the realiser
needs (KXmlGuiWindow, KActionCollection/KStandardAction, a QAbstractItemModel
whose virtuals forward to Rust callbacks, QTreeView, KIO jobs, KJob tracking,
KConfig, KAboutData, D-Bus registration) and contains no knowledge of the
archive manager. The KXMLGUI `.rc` file is generated from the central
definition. Rationale: the KDE apps this app sits beside (Dolphin, Ark, Kate)
are QtWidgets/KXmlGui, and their user-configurable toolbars and shortcuts,
command bar, and menu structure *are* the KDE idiom.

## Input from the project owner (2026-12-24)
Asked which they consider the KDE-assed ideal, the owner (a daily Plasma
user) answered: "For KDE, we think of Ark and Dolphin, primarily." This is
evidence about what the target *is*, not a ruling on how to build it; the
binding strategy and the tolerated amount of C++ remain fully open.

## Alternatives the opposition may champion
- **QML + Kirigami**, with the QML *generated* from the central definition and
  Rust exposed through cxx-qt (models as QAbstractItemModel subclasses): no
  hand-written C++ at all, and arguably where KDE is heading.
- **cxx-qt for QtWidgets** rather than a hand-rolled C ABI.
- **A machine-generated full C ABI for Qt** (if research found a viable one)
  instead of a hand-written shim.

## The judge must decide
Widgets vs QML; the binding strategy; how much C++/QML is tolerated and what
keeps it generic; and how the build discovers Qt and KF6.
