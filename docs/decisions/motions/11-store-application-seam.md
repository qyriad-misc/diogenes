# Motion 11 — The seam between the store library and the app's `update`

## Question
`ARCHITECTURE.md` conflict **C6**: no signature joins the app-independent
store library to the application's behaviour. Four rulings each fix a side of
it and none fixes the join:

- 0003 D1.2: a pure `update(state, input, changed) -> Vec<Effect>` is the only
  thing that mutates the store, over an `AppState`;
- 0001 D2.2: library code is not generic over the app's enums; it carries
  erased wire ids, and the app matches exhaustively at the typed edge;
- 0002 D7.2: store *library* code turns `ActionInvoked` into
  gather → consequence → "call the app's operation handler", identically on
  all platforms;
- 0009 D4: the app's `update` lives in `archiver-core`.

This type has lasting shape: every app written with the library, every test
of app behaviour, and the scale budget of 0003 all pass through it.

## Proposition (the consolidation's provisional resolution)
The store holds **one app-supplied trait object** (`StoreApplication`, a
provisional name), called only from inside the library's `update`, under the
same time budget, taking erased ids and returning effects:

- the library owns the generic state (documents, selections, prompts, jobs,
  observables' storage) and the generic transitions (gather, consequence,
  prompt answering, job events);
- the app implements the handler for each operation, and whatever app state
  it needs lives behind the trait object;
- the app's exhaustive match over its own operation enum is inside its
  implementation.

## Alternatives the opposition may champion
- **A generic store**, `Store<A: StoreApplication>`, with associated types
  for the app's state and typed ids: no dynamic dispatch, app state visible to
  the type system, at the cost of realisers and adapters becoming generic (or
  erased at their boundary) — which 0001 D2.2 forbids for *ids*, though
  perhaps not for *state*.
- **The app owns `update`; the library is functions.** `archiver-core` writes
  the top-level `update` and calls library functions for the generic
  transitions. Nothing is inverted, the app can see and order everything, and
  the library cannot forget a case the app needed.
- **Pure data in both directions**: the app supplies a *table* (operation id
  → a pure function pointer or an enum of effect recipes) rather than a trait
  object, keeping `update` closed over data that can be inspected and tested
  without constructing an application.
- A different split of which state the library owns.

## The judge must decide
The exact Rust signatures at the join (trait or type, method set, what is
passed and returned, where app state lives, how observables and the change
set are reached), how app behaviour is tested without a toolkit, how the
time budget of 0003 is enforced across the join, and the final names.
