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
- **The program was not kept.** The steps in the report are what it did, written
  from those two records. *Before this is sent, it should be built again and
  its output pasted in*, so that the report carries a program that its reader
  can run. Say so and it will be done; it needs an hour.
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

Build a program against the library with `-fsanitize=address` that

1. makes a `KCoreConfigSkeleton` (for a file of its own),
2. calls `KCoreConfigSkeleton_AddItemPath` with the skeleton, a name, and an
   empty string for `reference`,
3. calls `KCoreConfigSkeleton_Load` on the skeleton,
4. reads the item's value.

AddressSanitizer reports `stack-use-after-return`, and says that the memory
access is inside the variable `reference_QString` of the wrapper. `load()`
alone reports nothing where KConfig itself is not built with the sanitizer; the
report comes when the instrumented wrapper code next touches the item.

*(The output of a run goes here before this is sent.)*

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
