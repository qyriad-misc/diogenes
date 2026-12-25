use diogenes_store::{CollectionSnapshot, DocumentId, StoreView};

fn of_a_view(view: StoreView<'_>, document: DocumentId) {
    let _ = view.entries(document);
}

fn of_a_snapshot(snapshot: &CollectionSnapshot) {
    for _entry in snapshot {}
}

fn main() {}
