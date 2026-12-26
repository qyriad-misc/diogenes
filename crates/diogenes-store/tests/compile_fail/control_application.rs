use diogenes_store::{
    ComputedParamRequest, NoticeAnswer, ObservableWriter, OperationCall, OperationOutcome, OperationRefusal, ParamValue, StoreApplication, StoreNotice,
    StoreUpdateScope, StoreView,
};

#[derive(Debug)]
struct Shelf;

impl StoreApplication for Shelf {
    fn perform(&mut self, _: OperationCall<'_>, _: &mut StoreUpdateScope<'_>) -> OperationOutcome {
        OperationOutcome::Completed
    }

    fn compute_param(&self, _: ComputedParamRequest<'_>, _: StoreView<'_>) -> Result<ParamValue, OperationRefusal> {
        Ok(ParamValue::Flag(true))
    }

    fn notice(&mut self, notice: StoreNotice<'_>, _: &mut StoreUpdateScope<'_>) -> NoticeAnswer {
        match notice {
            StoreNotice::OpenResolved { .. } => NoticeAnswer::Nothing,
            StoreNotice::DocumentClosing { .. } => NoticeAnswer::Nothing,
            StoreNotice::DocumentFile { .. } => NoticeAnswer::Nothing,
            StoreNotice::JobEnded { .. } => NoticeAnswer::Nothing,
            StoreNotice::QuestionChosen { .. } => NoticeAnswer::Nothing,
        }
    }

    fn arrangement(&self, _: diogenes_store::DocumentId, _: diogenes_ui_model::CollectionId, _: StoreView<'_>) -> diogenes_store::CollectionArrangement {
        Default::default()
    }

    fn derive_observables(&self, _: &mut ObservableWriter<'_>) {}
}

fn main() {}
