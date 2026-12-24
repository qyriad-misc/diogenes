# The name

As of 2026-12-24. Checked by web search and registry lookups; nothing here is
from memory alone. The owner chose **Diogenes** on 2026-12-24 ("Behold: a
native GUI toolkit").

## What the name alludes to, and how well each allusion holds up

| Claim | Status | Source |
|---|---|---|
| *Diogenes* is a genus of hermit crabs, named by Dana in 1851 | True | [GBIF](https://gbif.org/species/3254413), [Wikipedia: Diogenes (crustacean)](https://en.wikipedia.org/wiki/Diogenes_(crustacean)) |
| It belongs to Diogenidae, the "left-handed hermit crabs" | True | [Wikipedia: Diogenidae](https://en.wikipedia.org/wiki/Diogenidae) |
| The *genus* is named after Diogenes the Cynic | **Not documented for the genus.** The link to the philosopher is documented for Linnaeus's species *Cancer diogenes* and in Merriam-Webster's entry "Diogenes crab" ("…lived in a tub"). It is a reasonable inference for Dana's genus, not a sourced fact. | [Wikipedia: Petrochirus diogenes](https://en.wikipedia.org/wiki/Petrochirus_diogenes), [Merriam-Webster](https://www.merriam-webster.com/dictionary/Diogenes%20crab) |
| Diogenes of Sinope lived in a *pithos* (a large storage jar), not a barrel | True; Diogenes Laërtius 6.23, which Hicks translates as "tub" | [Wikipedia: Diogenes](https://en.wikipedia.org/wiki/Diogenes), [D.L. book 6 at Perseus](https://www.perseus.tufts.edu/hopper/text?doc=Perseus%3Atext%3A1999.01.0258%3Abook%3D6%3Achapter%3D2) |
| The plucked chicken, answering Plato's "featherless biped" | True, at D.L. 6.40. The words there are "Here is Plato's man"; "Behold, a man!" is the popular paraphrase. | same Perseus text |

So `VISION.md` says the crab *shares its name with* the philosopher rather
than that it was named for him.

## Collisions (exact-name matches only)

- **Peter Heslin's Diogenes**, a desktop tool for searching classical Greek
  and Latin texts: active (v4.7.2 in February 2025, commits to May 2025), and
  it owns the AUR package name `diogenes`.
  [releases](https://github.com/pjheslin/diogenes/releases),
  [commits](https://github.com/pjheslin/diogenes/commits/master),
  [AUR](https://aur.archlinux.org/packages/diogenes)
- PyPI and npm `diogenes` are taken.
  [PyPI](https://pypi.org/project/diogenes/), [npm](https://www.npmjs.com/package/diogenes)
- Debian once shipped an unrelated CMS of the name (sarge through lenny).
  [sources.debian.org](https://sources.debian.org/src/diogenes/)
- crates.io `diogenes`: free at the time of checking.
  [API](https://crates.io/api/v1/crates/diogenes)
- No exact match in Homebrew (formula or cask), nixpkgs `pkgs/by-name`,
  Flathub or Fedora. No archive tool of this name was found anywhere.

Consequence: a distribution package would need a qualified name on the AUR
(and should not be confused with Heslin's tool in descriptions).

## Not checked, or checked weakly

- Repology was unreachable.
- winget and Mac App Store searches are fuzzy; only exact matches were looked
  for.
- nixpkgs was checked only under `pkgs/by-name`.

## Names considered and set aside

Recorded so they need not be re-researched. "Crate" is crates.io.

| Name | Idea | Why not |
|---|---|---|
| Pagurus | type genus of hermit crabs | crate taken by a Rust game engine ([sile/pagurus](https://github.com/sile/pagurus)) |
| Yadokari | Japanese for hermit crab, "dwelling-borrower" ([Wiktionary](https://en.wiktionary.org/wiki/宿借り)) | viable runner-up; crate free; a groovebox firmware and some lodging CLIs share it |
| Hermit | — | crowded: Hermit unikernel owns the crate, Cash App's hermit is the Homebrew formula |
| Coenobita, Bernard | land hermit crabs; French *bernard-l'ermite* | both crates taken |
| Sepia | cuttlefish genus + archival tone | crate taken; several projects |
| PITA | "Platform-Idiomatic Tool for Archives" | crate free; the joke cuts both ways |
| Vernacular (for the UI library) | vernacular architecture | the crate is a Rust *localisation* library — confusingly adjacent |
| Ambrose | "when in Rome": Augustine, Ep. 54.2.3, quoting Ambrose ([text](https://www.newadvent.org/fathers/1102054.htm)) | free but opaque |
| Paguro, Inquiline, Pithos | — | each is already a closely adjacent product (a native macOS web-app workspace; "Android apps on your Mac, as Mac apps"; a container-file-format CLI) |

Free on crates.io at the time of checking and possibly useful for the UI
abstraction library, should it want its own name: `idiolect`, `demotic`,
`genius-loci`, `lodger`, `denizen`, `caddis`.
