//! What jobs of earlier runs left behind, told to the store.

use diogenes_job_host::{JobHostConfig, sweep_in_background};
use diogenes_store::{Message, StoreInbox};

/// Has removed, in the background, what jobs of an earlier run have left and nobody was there to
/// remove (0008 §5 G2), and posts to `inbox` everything that is found (0033 section 6). The store
/// logs it, and tells a person of what they can act on.
///
/// `config` is that of the job host: its journals are what is gone through. Call it once, when the
/// store has been started. It is no reason for the app to go on running: what is found after its end
/// is found again at the next start.
pub fn sweep_into(inbox: &StoreInbox, config: &JobHostConfig) {
    let inbox = inbox.clone();
    sweep_in_background(config, move |finding| inbox.post(Message::EarlierRunSwept { finding }));
}
