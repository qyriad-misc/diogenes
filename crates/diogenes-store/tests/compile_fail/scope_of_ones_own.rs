use diogenes_store::{Effect, RequestAttendance, StoreState, StoreUpdateScope};

fn borrow_a_scope(state: &mut StoreState, effects: &mut Vec<Effect>) {
    let _ = StoreUpdateScope { state, effects, attendance: RequestAttendance::Attended };
}

fn main() {}
