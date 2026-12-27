# Which measures the four platforms give in their guidelines, and which only in their apps

As of 2026-12-27, for motion 61. Pages and source, read; nothing was run or measured on a screen.

| | What the guidelines give as a number | What they leave open |
|---|---|---|
| **GNOME** | the smallest sizes to support: 360×294 px for a phone, 1024×600 px for a desktop ([adaptive.rst](https://gitlab.gnome.org/Teams/Websites/developer.gnome.org-hig/-/blob/main/source/guidelines/adaptive.rst)). A search over the whole source of the guidelines, `main`, for "spacing" and "margin" and for numbers in px found no room between or around controls | everything else |
| **KDE** | room by *named units* and not by number: "Use the Kirigami standard units consistently", `smallSpacing` between related items, `largeSpacing` between groups and at a window's edge; "Fixed-size UI elements, including default and minimum window sizes: gridUnit (18px) multiplied as needed" ([Layout and navigation](https://develop.kde.org/hig/layout_and_nav/)) | what a program in QtWidgets does, which has no Kirigami units; there the style answers (`QStyle::pixelMetric`) |
| **macOS** | in the pages on layout, buttons, alerts and windows, every number of points that was found is said of tvOS or visionOS, or is about a picture's padding within a button ([layout](https://developer.apple.com/design/human-interface-guidelines/layout) and the others, their JSON searched) | the rest. Other pages were not searched, and no Apple template was looked at |
| **Windows** | 8 epx between buttons, between a control and its header; 12 epx between a control and its label, and between areas of content; 16 epx from a surface's edge to its text ([Content layout and spacing](https://learn.microsoft.com/windows/apps/design/basics/content-basics)) | sizes of dialogs and widths of columns are not on that page |

**First-party apps have the numbers in their source.** Files' popover for running operations is what our jobs popover is a copy of ([nautilus-progress-indicator.blp](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-indicator.blp), [nautilus-progress-info-widget.blp](https://github.com/GNOME/nautilus/blob/50.5/src/resources/ui/nautilus-progress-info-widget.blp), 50.5):

| | Files | Ours (`crates/diogenes-realise-gnome/src/job/row.rs`) |
|---|---|---|
| the rows scroll beyond | 270 px (`max-content-height`) | 480 |
| the words | at least 300 px, at most 40 characters, one line cut in the middle; the line below wraps | wrap at 30 characters |
| room around and between | 6 px | 12 and 6 |

Files gives its search entry no width in the header bar's file or in `nautilus-query-editor.c`; so "as wide as Files' search entry becomes, more or less" (`search.rs:86`) was not confirmed.
Three of KDE's numbers were: Ark's 2 px around its search line ([part.cpp](https://github.com/KDE/ark/blob/v26.12.0/part/part.cpp#L146)), its welcome picture `SizeEnormous` ([welcomeview.cpp](https://github.com/KDE/ark/blob/v26.12.0/app/welcomeview/welcomeview.cpp#L52)), and Dolphin's `VERTICAL_SPACER_HEIGHT = 12` ([global.h](https://github.com/KDE/dolphin/blob/v26.12.0/src/global.h#L55)). And KDE's 500 ms before a job shows ([kwidgetjobtracker.cpp, 6.33.0](https://github.com/KDE/kjobwidgets/blob/v6.33.0/src/kwidgetjobtracker.cpp#L79)).

**To falsify:** search the guidelines' sources again; run Files with six copies at once and see its popover scroll.
