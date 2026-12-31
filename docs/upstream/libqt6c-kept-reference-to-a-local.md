# libqt6c: `KCoreConfigSkeleton_AddItemString` and its kin hand KConfig a reference to a local that is gone

Drafted 2026-12-31. **Not sent.**

## For the owner

**Where it would go.** An issue at <https://github.com/rcalixte/libqt6c>. The
library is generated, so the mend belongs in its generator; the report says
what is wrong in the output and leaves the generator to its author.

**What was run, and what was only read.**

- *Run, twice, by two agents independently, on 2026-12-26* (Qt 6.12.1, KDE
  Frameworks 6.33.0, libqt6c at `08f963ec`): a small program that adds a path
  item through the C function, calls `load()`, and reads the item, built with
  AddressSanitizer. It reports `stack-use-after-return`, naming the local
  `reference_QString` of the generated function
  (`docs/decisions/briefs/26-against.md`, `docs/decisions/0038-the-kde-bindings-size.md`,
  "What was checked").
- *Run again, by me, on 2026-12-31,* against the library's own checkout at
  `08f963ec` (not our vendored part), with GCC 16.2.0, Qt 6.12.1 and KDE
  Frameworks 6.33.0: the program in `libqt6c-kept-reference/repro.cpp`, beside
  this file, built together with the library's
  `src/extras-kconfig/libkcoreconfigskeleton.cpp` and nothing else of it. Its
  whole output is in `libqt6c-kept-reference/output.txt`, and the part that
  matters is in the report. The paths in it are shortened: the folder it was
  built in is cut off, nothing else. The command in the report is written
  for an ordinary system, with `pkg-config`; what was run here, in our Nix
  shell, is `libqt6c-kept-reference/build-as-run.sh`, and the two differ only
  in where Qt and KConfig are found.
- *What that run taught, and the report now says:* the sanitizer speaks only
  when code that it instruments reads through the reference. Reading the item
  with the library's own `KCoreConfigSkeleton__ItemPath_Property` reports
  nothing (run: it prints the value and exits with 0), because that call and
  the writes of `load()` are inside KConfig's library. The program therefore
  reads with `item->value()`, which is inline in KConfig's header. It is a C++
  program for that reason; the library has no function for `value()`.
- *Read:* the generated source at `08f963ec`, which is still the head of
  `master` on 2026-12-31 (checked with `git ls-remote` and by fetching the
  file), and KConfig at `v6.33.0`.
- *Counted, in our vendored part of the library only:* 67 functions take a
  `libqt_string`, `libqt_list` or `libqt_map` that stands for a non-const C++
  reference. Most of those are harmless: the callee copies. We did not go
  through the whole library, so the report claims only the KConfig family.
- *Not checked:* whether the author already knows, or documents such parameters
  somewhere as unsupported. Look at the open issues first.

**What we do meanwhile.** We do not call these functions; a check of ours
refuses them (`0004` D3 rule 8, `kde-check`). Nothing waits on an answer.

**Names.** The report names no person and no project of ours.

## The report

**Title:** `KCoreConfigSkeleton_AddItemString`, `…AddItemPath`, `…AddItemPassword`: KConfig keeps a reference to a temporary of the wrapper (use after return)

**Version:** libqt6c `08f963ecdfe31729283c4bb1b340212706f5fac3` ("CHANGELOG: 6.8.2 rev96", 18 December 2026); KDE Frameworks 6.33.0; Qt 6.12.1; Linux x86-64.

### Summary

`KCoreConfigSkeleton::addItemString(const QString &name, QString &reference, …)`
does not copy `reference`. The item it makes keeps the reference and writes to
it whenever the configuration is loaded or the item is set: the caller's
`QString` is the item's storage, for as long as the item lives.

The generated C function takes that parameter by value as a `libqt_string`,
builds a local `QString` from it, and passes the local. When the function
returns, the item holds a reference to a `QString` that no longer exists. Every
later `load()` of the skeleton, and every `setValue()` or `setDefault()` of the
item, writes through it.

It is quiet: with the usual build nothing crashes at once, because the stack
slot is merely reused.

### Where

[`src/extras-kconfig/libkcoreconfigskeleton.cpp`, lines 623 to 627](https://github.com/rcalixte/libqt6c/blob/08f963ecdfe31729283c4bb1b340212706f5fac3/src/extras-kconfig/libkcoreconfigskeleton.cpp#L623):

```cpp
KCoreConfigSkeleton__ItemString* KCoreConfigSkeleton_AddItemString(KCoreConfigSkeleton* self, const libqt_string name, libqt_string reference) {
    QString name_QString = QString::fromUtf8(name.data, name.len);
    QString reference_QString = QString::fromUtf8(reference.data, reference.len);
    return self->addItemString(name_QString, reference_QString);
}
```

`KCoreConfigSkeleton_AddItemPassword` (line 629) and `KCoreConfigSkeleton_AddItemPath`
(line 635) are the same, and so are their overloads with more parameters
(`…AddItemString3`, `…4`, and the like).

In KConfig, [`kcoreconfigskeleton.h`, v6.33.0, line 417](https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/core/kcoreconfigskeleton.h#L417):

```cpp
    T &mReference; // Stores the value for this item
```

and, for one of the places that write to it, [`kcoreconfigskeleton.cpp`, line 320](https://invent.kde.org/frameworks/kconfig/-/blob/v6.33.0/src/core/kcoreconfigskeleton.cpp#L320):

```cpp
        mReference = cg.readEntry(mKey, d_ptr->mBuiltinDefault.toString());
```

`addItemString` itself passes the reference on to the item's constructor
(`kcoreconfigskeleton.cpp`, lines 1445 to 1451).

### To see it

`repro.cpp` (attached) makes a `KCoreConfigSkeleton`, adds a path item through
`KCoreConfigSkeleton_AddItemPath`, calls `KCoreConfigSkeleton_Load`, and reads
the item:

```cpp
    KCoreConfigSkeleton* skeleton = KCoreConfigSkeleton_New();
    KCoreConfigSkeleton_SetCurrentGroup(skeleton, text("General"));

    // The item keeps a reference to its second argument. Here that is a local of the wrapper.
    KCoreConfigSkeleton__ItemPath* item = KCoreConfigSkeleton_AddItemPath(skeleton, text("Folder"), text("as it was given"));

    // Writes the stored value, or the default, through that reference.
    KCoreConfigSkeleton_Load(skeleton);

    // Reads through it.
    const QString value = item->value();
```

Built with the one generated file it needs, and the sanitizer (the `-I` for Qt
and KConfig as they are on your system):

```sh
g++ -std=c++20 -g -O0 -fPIC -fsanitize=address -fno-omit-frame-pointer \
    -I libqt6c/src -I libqt6c/src/extras-kconfig \
    $(pkg-config --cflags Qt6Core) -I /usr/include/KF6/KConfigCore -I /usr/include/KF6/KConfig \
    repro.cpp libqt6c/src/extras-kconfig/libkcoreconfigskeleton.cpp \
    -lKF6ConfigCore $(pkg-config --libs Qt6Core) -o repro
ASAN_OPTIONS=detect_stack_use_after_return=1 ./repro
```

GCC 16.2.0, with the paths shortened:

```
==1175==ERROR: AddressSanitizer: stack-use-after-return on address 0x7bfff15f00d0 at pc 0x5555555684e1 bp 0x7ffffffd5230 sp 0x7ffffffd5228
READ of size 8 at 0x7bfff15f00d0 thread T0
    #0 0x5555555684e0 in QArrayDataPointer<char16_t>::QArrayDataPointer(QArrayDataPointer<char16_t> const&) …/include/QtCore/qarraydatapointer.h:36
    #1 0x555555568052 in QString::QString(QString const&) …/include/QtCore/qstring.h:1398
    #2 0x555555567d4d in main repro.cpp:57

Address 0x7bfff15f00d0 is located in stack of thread T0 at offset 208 in frame
    #0 0x555555570889 in KCoreConfigSkeleton_AddItemPath libqt6c/src/extras-kconfig/libkcoreconfigskeleton.cpp:635

  This frame has 7 object(s):
    [32, 48) '<unknown>'
    [64, 80) 'name' (line 635)
    [96, 112) 'reference' (line 635)
    [128, 152) 'name_QString' (line 636)
    [192, 216) 'reference_QString' (line 637) <== Memory access at offset 208 is inside this variable
```

The read is reported and the writes are not, because the sanitizer sees only
code that it has instrumented: `load()` writes through the same reference inside
KConfig's library, and so does a read with `KCoreConfigSkeleton__ItemPath_Property`,
which reports nothing. `value()` is inline in KConfig's header, so the program
reads with that. Without the sanitizer nothing is seen at all.

### The same shape elsewhere

The library already does the right thing where the reference's type crosses as
a pointer: `KCoreConfigSkeleton_AddItemBool` takes `bool* reference` and passes
`*reference` (line 646), and `…AddItemInt` and `…AddItemProperty` (a
`QVariant*`) are alike. There the caller owns the storage, as in C++.

The fault is where the type crosses *by value* and is rebuilt as a local:
`QString` as `libqt_string`, and by reading (not run) `QStringList` and
`QList<int>` as `libqt_list` in `KCoreConfigSkeleton_AddItemStringList`
(line 711) and `…AddItemIntList`, and the `Item…` constructors behind them. Only
the string functions above were run.

More generally: a non-const reference parameter in C++ says either "I will
write my answer here" or "I will keep this". A parameter passed by value from C
can serve neither. Where the callee only reads and copies, as most do, nothing
is lost.

### What might be done

For the `addItem…` family the item needs storage that lives as long as it does.
Some ways, none of which I can judge from outside the generator:

- take a pointer to storage that the caller owns (a `QString*`, as `bool*` and
  `QVariant*` are taken now), and say that it must outlive the item, as the C++
  does;
- have the wrapper allocate the `QString` and tie its life to the item's;
- leave these functions out, and say in the documentation to use
  `KCoreConfigSkeleton_AddItemProperty` with a `QVariant` that the caller keeps
  alive (that is what we do).

A list of the functions whose C++ parameter is a non-const reference, in the
documentation or as a warning from the generator, would let callers see which
ones to look at.
