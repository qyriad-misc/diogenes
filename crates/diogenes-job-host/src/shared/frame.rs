//! Messages between a host and its worker (0008 §2): a length of four bytes,
//! little-endian, and that many bytes of `postcard`, at most 16 MiB.
//!
//! # What does not fit a frame
//!
//! Some legal values do not (0014 Deferred 1): a specification that names some
//! 600 000 scattered entries is larger. Such a message goes on in the next frame. A
//! frame that is exactly full says that there is more, and a message ends with the
//! first one that is not, which may be empty. So a message that fits is one frame,
//! as ruled, and one that does not is no error, and nobody has to ask in advance.

use std::fmt;
use std::io::{self, Read};

use serde::Serialize;
use serde::de::DeserializeOwned;

/// The most a frame holds.
const FULL_FRAME: usize = 16 * 1024 * 1024;

/// The most that is read as one message. It is no limit on what a job may be asked,
/// being forty times what it takes to name a million entries; it is there so that
/// a worker gone wrong cannot have the app keep whatever it sends.
pub(crate) const LONGEST_MESSAGE: usize = 1024 * 1024 * 1024;

/// The most that is read as a hello, which comes from who knows whom.
pub(crate) const LONGEST_HELLO: usize = 64 * 1024;

/// Why a message could not be read.
#[derive(Debug)]
pub(crate) enum FrameTrouble {
    Io(io::Error),
    /// It ended within a message.
    CutShort,
    /// The four bytes are no length of ours: whoever writes there is no worker
    /// and no host.
    NotAFrame { length: usize },
    TooLong { most: usize },
    NotUnderstood(postcard::Error),
}

impl fmt::Display for FrameTrouble {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "{error}"),
            Self::CutShort => write!(f, "it stopped in the middle of a message"),
            Self::NotAFrame { length } => write!(f, "what it said is not in this app's format (a length of {length} bytes)"),
            Self::TooLong { most } => write!(f, "it sent a message of more than {most} bytes"),
            Self::NotUnderstood(error) => write!(f, "it sent a message that makes no sense: {error}"),
        }
    }
}

/// `message` as it is to be written: in one piece and in one call, so that a crash
/// between two of them cannot leave half of one.
pub(crate) fn encoded(message: &impl Serialize) -> Result<Vec<u8>, postcard::Error> {
    Ok(in_frames_of(FULL_FRAME, postcard::to_extend(message, vec![0; LENGTH])?))
}

/// The next message, or `None` if the other end has closed the stream after the
/// last one.
///
/// Memory is taken as bytes arrive and not as a length announces them.
pub(crate) fn read_message<T: DeserializeOwned>(input: &mut impl Read, most: usize) -> Result<Option<T>, FrameTrouble> {
    let Some(bytes) = read_frames_of(FULL_FRAME, input, most)? else { return Ok(None) };
    postcard::from_bytes(&bytes).map(Some).map_err(FrameTrouble::NotUnderstood)
}

const LENGTH: usize = 4;

/// `message` starts with room for one length.
fn in_frames_of(full: usize, mut message: Vec<u8>) -> Vec<u8> {
    let length_of = |bytes: usize| u32::try_from(bytes).expect("no frame is that large").to_le_bytes();
    let body = message.len() - LENGTH;
    if body < full {
        message[..LENGTH].copy_from_slice(&length_of(body));
        return message;
    }

    let mut frames = Vec::with_capacity(message.len() + (body / full + 1) * LENGTH);
    let mut rest = &message[LENGTH..];
    loop {
        let (frame, after) = rest.split_at(rest.len().min(full));
        frames.extend(length_of(frame.len()));
        frames.extend(frame);
        rest = after;
        if frame.len() < full {
            return frames;
        }
    }
}

fn read_frames_of(full: usize, input: &mut impl Read, most: usize) -> Result<Option<Vec<u8>>, FrameTrouble> {
    let mut message = Vec::new();
    loop {
        let mut length = Vec::with_capacity(LENGTH);
        input.take(LENGTH as u64).read_to_end(&mut length).map_err(FrameTrouble::Io)?;
        let length = match <[u8; LENGTH]>::try_from(length) {
            Ok(length) => u32::from_le_bytes(length) as usize,
            Err(nothing) if nothing.is_empty() && message.is_empty() => return Ok(None),
            Err(_) => return Err(FrameTrouble::CutShort),
        };
        if length > full {
            return Err(FrameTrouble::NotAFrame { length });
        }
        if message.len() + length > most {
            return Err(FrameTrouble::TooLong { most });
        }
        if input.take(length as u64).read_to_end(&mut message).map_err(FrameTrouble::Io)? < length {
            return Err(FrameTrouble::CutShort);
        }
        // It may have been full to the last byte, and then an empty one follows.
        if length < full {
            return Ok(Some(message));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FULL: usize = 8;

    fn framed(body: &[u8]) -> Vec<u8> {
        in_frames_of(FULL, [&[0; LENGTH], body].concat())
    }

    fn read(mut bytes: &[u8]) -> Result<Option<Vec<u8>>, FrameTrouble> {
        read_frames_of(FULL, &mut bytes, 100)
    }

    #[test]
    fn a_message_that_fits_is_one_frame_and_its_length_is_as_ruled() {
        assert_eq!(framed(b"abc"), b"\x03\0\0\0abc");
        assert_eq!(framed(b""), b"\0\0\0\0");
    }

    #[test]
    fn a_message_of_any_length_comes_back_whole_and_alone() {
        for length in 0..=3 * FULL + 1 {
            let body: Vec<u8> = (0..length as u8).collect();
            let bytes = [framed(&body), framed(b"next")].concat();
            let mut rest = &bytes[..];
            assert_eq!(read_frames_of(FULL, &mut rest, 100).unwrap(), Some(body), "{length}");
            assert_eq!(read_frames_of(FULL, &mut rest, 100).unwrap(), Some(b"next".to_vec()), "{length}");
            assert_eq!(read_frames_of(FULL, &mut rest, 100).unwrap(), None);
        }
    }

    /// Wherever it is cut, also between two frames of one message.
    #[test]
    fn a_message_that_is_cut_short_is_no_message() {
        let whole = framed(&[7; 2 * FULL]);
        assert!(matches!(read(&[]), Ok(None)));
        for length in 1..whole.len() {
            assert!(matches!(read(&whole[..length]), Err(FrameTrouble::CutShort)), "{length}");
        }
    }

    #[test]
    fn words_are_no_frame_and_no_message_grows_for_ever() {
        assert!(matches!(read(b"Usage: tar [OPTION...]"), Err(FrameTrouble::NotAFrame { .. })));
        assert!(matches!(read(&framed(&[7; 101])), Err(FrameTrouble::TooLong { most: 100 })));
        assert!(matches!(read(&framed(&[7; 100])), Ok(Some(_))));
    }

    #[test]
    fn what_is_written_is_read() {
        let bytes = encoded(&("a name", 7u64)).unwrap();
        assert_eq!(read_message::<(String, u64)>(&mut &bytes[..], LONGEST_MESSAGE).unwrap(), Some(("a name".to_owned(), 7)));
        assert!(matches!(read_message::<(String, u64)>(&mut &b"\x01\0\0\0\x05"[..], LONGEST_MESSAGE), Err(FrameTrouble::NotUnderstood(_))));
    }
}
