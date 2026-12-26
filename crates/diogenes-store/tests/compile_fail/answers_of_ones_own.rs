use diogenes_store::{OperationItemOutcome, OperationItemOutcomes, OperationOutcome};
use diogenes_ui_model::ParamId;

fn answer_for_fewer(param: ParamId, items: Vec<OperationItemOutcome>) -> OperationOutcome {
    OperationOutcome::ForEach(OperationItemOutcomes { param, items })
}

fn main() {}
