//! What a host reads of a worker, and a worker of a host, from any bytes.
#![no_main]

#[path = "../../../crates/diogenes-job-host/src/shared/frame.rs"]
#[allow(dead_code, reason = "the host's and the worker's")]
mod frame;

use std::collections::VecDeque;

use diogenes_job_model::JobCommand;
use diogenes_job_proto::{JobEvent, JobHello, JobSpec};
use libfuzzer_sys::fuzz_target;
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Every message there is, until something is wrong.
fn all_of<T: Serialize + DeserializeOwned + PartialEq + std::fmt::Debug>(mut input: &[u8]) {
    while let Ok(Some(message)) = frame::read_message::<T>(&mut input, frame::LONGEST_MESSAGE) {
        let again = frame::encoded(&message).unwrap();
        assert_eq!(frame::read_message::<T>(&mut &again[..], frame::LONGEST_MESSAGE).unwrap(), Some(message));
    }
}

fuzz_target!(|input: (u8, &[u8])| {
    let (which, bytes) = input;
    // Without a length in front, since finding one that fits is no work for a fuzzer.
    let framed = [&(bytes.len() as u32).to_le_bytes()[..], bytes].concat();
    for bytes in [bytes, &framed] {
        match which % 4 {
            0 => all_of::<JobEvent>(bytes),
            1 => all_of::<(JobSpec, VecDeque<JobCommand>)>(bytes),
            2 => all_of::<JobCommand>(bytes),
            _ => all_of::<JobHello>(bytes),
        }
    }
});
