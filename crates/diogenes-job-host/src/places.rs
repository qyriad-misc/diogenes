//! Where the files are that somebody wants to open, asked for off the UI thread (0066 section 4).
//!
//! Finding out is a system call on a path that may be on a dead network mount, where it never returns, as with
//! the devices in `device`. So nobody waits for it longer than their patience, at most [`MOST_ASKED_AT_ONCE`]
//! threads are out asking, and a path that one of them is stuck on is not asked for again.

use std::collections::VecDeque;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use diogenes_job_engine::resolved_place;

const MOST_ASKED_AT_ONCE: usize = 4;

/// Why a place is not known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FilePlaceNotFound {
    NothingThere,
    /// Or too many others are still being waited for.
    NoAnswerInTime,
    /// In the system's words.
    Refused(String),
}

type Answer = Result<PathBuf, FilePlaceNotFound>;
type Resolver = dyn Fn(&Path) -> io::Result<PathBuf> + Send + Sync;

/// Finds places. Every clone counts among the same few that are out asking.
#[derive(Clone)]
pub struct FilePlaces {
    questions: Arc<Mutex<Questions>>,
    resolver: Arc<Resolver>,
}

impl fmt::Debug for FilePlaces {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FilePlaces").field("questions", &self.questions).finish_non_exhaustive()
    }
}

impl Default for FilePlaces {
    fn default() -> Self {
        Self::asking(resolved_place)
    }
}

#[derive(Debug, Default)]
struct Questions {
    /// A thread is out for each.
    asked: Vec<Question>,
    /// No thread is free.
    waiting: VecDeque<Question>,
    last_request: u64,
}

#[derive(Debug)]
struct Question {
    file: PathBuf,
    asked_at: Instant,
    askers: Vec<Asker>,
}

#[derive(Debug)]
struct Asker {
    request: u64,
    /// Which of the files of that request it is.
    position: usize,
    answers: Sender<(usize, Answer)>,
}

impl FilePlaces {
    fn asking(resolver: impl Fn(&Path) -> io::Result<PathBuf> + Send + Sync + 'static) -> Self {
        Self { questions: Arc::default(), resolver: Arc::new(resolver) }
    }

    /// Has `answered` called once, on another thread, with where each of `files` is, in their order: as soon as
    /// all are known, and when `patience` is over at the latest. Returns at once.
    ///
    /// If no thread can be had, `answered` is called on this one, before this returns.
    pub fn find(&self, files: Vec<PathBuf>, patience: Duration, answered: impl FnOnce(Vec<Answer>) + Send + 'static) {
        let many = files.len();
        let until = Instant::now() + patience;
        let (answers, incoming) = channel();
        let request = self.ask(files, patience, &answers);
        drop(answers);

        let answered = Arc::new(Mutex::new(Some(answered)));
        let (questions, answers_it) = (self.questions.clone(), answered.clone());
        let collecting = std::thread::Builder::new().name("file-places".to_owned()).spawn(move || {
            let places = collected(many, &incoming, until);
            lock(&questions).forget(request);
            if let Some(answered) = lock(&answers_it).take() {
                answered(places);
            }
        });
        if let Err(error) = collecting {
            lock(&self.questions).forget(request);
            if let Some(answered) = lock(&answered).take() {
                answered(vec![Err(no_thread(&error)); many]);
            }
        }
    }

    fn ask(&self, files: Vec<PathBuf>, patience: Duration, answers: &Sender<(usize, Answer)>) -> u64 {
        let now = Instant::now();
        let mut questions = lock(&self.questions);
        questions.last_request += 1;
        let request = questions.last_request;
        for (position, file) in files.into_iter().enumerate() {
            let asker = Asker { request, position, answers: answers.clone() };
            // Asked for so long ago already that whoever asked has given up.
            let is_stuck = |question: &Question| now.duration_since(question.asked_at) >= patience;
            let Questions { asked, waiting, .. } = &mut *questions;
            if let Some(question) = asked.iter_mut().find(|question| question.file == file) {
                if is_stuck(question) { asker.hears(Err(FilePlaceNotFound::NoAnswerInTime)) } else { question.askers.push(asker) }
            } else if let Some(question) = waiting.iter_mut().find(|question| question.file == file) {
                question.askers.push(asker);
            } else if asked.len() < MOST_ASKED_AT_ONCE {
                asked.push(Question { file: file.clone(), asked_at: now, askers: vec![asker] });
                self.send_out(file, &mut questions);
            } else if asked.iter().all(is_stuck) {
                asker.hears(Err(FilePlaceNotFound::NoAnswerInTime));
            } else {
                waiting.push_back(Question { file, asked_at: now, askers: vec![asker] });
            }
        }
        request
    }

    /// `file` is among the asked. Its thread goes on with those that wait.
    fn send_out(&self, file: PathBuf, questions: &mut Questions) {
        let (shared, resolver, first) = (self.questions.clone(), self.resolver.clone(), file.clone());
        let asking = std::thread::Builder::new().name("file-place".to_owned()).spawn(move || {
            let mut next = Some(first);
            while let Some(file) = next {
                let answer = resolver(&file).map_err(|error| match error.kind() {
                    io::ErrorKind::NotFound => FilePlaceNotFound::NothingThere,
                    _ => FilePlaceNotFound::Refused(error.to_string()),
                });
                let mut questions = lock(&shared);
                questions.answer(&file, &answer);
                next = questions.waiting.pop_front().map(|question| {
                    let file = question.file.clone();
                    questions.asked.push(Question { asked_at: Instant::now(), ..question });
                    file
                });
            }
        });
        if let Err(error) = asking {
            questions.answer(&file, &Err(no_thread(&error)));
        }
    }
}

impl Questions {
    fn answer(&mut self, file: &Path, answer: &Answer) {
        if let Some(at) = self.asked.iter().position(|question| question.file == file) {
            for asker in self.asked.swap_remove(at).askers {
                asker.hears(answer.clone());
            }
        }
    }

    /// Whoever made this request has been answered. What only they wanted to know is not asked for any more; a
    /// thread that is out cannot be called back.
    fn forget(&mut self, request: u64) {
        self.waiting.retain_mut(|question| {
            question.askers.retain(|asker| asker.request != request);
            !question.askers.is_empty()
        });
    }
}

impl Asker {
    fn hears(self, answer: Answer) {
        // It has given up if this fails, and has said so to whoever asked it.
        let _ = self.answers.send((self.position, answer));
    }
}

fn collected(many: usize, incoming: &Receiver<(usize, Answer)>, until: Instant) -> Vec<Answer> {
    let mut places = vec![Err(FilePlaceNotFound::NoAnswerInTime); many];
    for _ in 0..many {
        let Ok((position, answer)) = incoming.recv_timeout(until.saturating_duration_since(Instant::now())) else { break };
        places[position] = answer;
    }
    places
}

fn no_thread(error: &io::Error) -> FilePlaceNotFound {
    FilePlaceNotFound::Refused(format!("no thread could be started to ask for it: {error}"))
}

/// What a thread that panicked left is as good as before: each change is one step.
fn lock<T>(shared: &Mutex<T>) -> MutexGuard<'_, T> {
    shared.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

    use super::*;

    /// Far more than a loaded runner needs to answer.
    const LONG: Duration = Duration::from_secs(30);
    /// And what one that is told at once does not need.
    const SHORT: Duration = Duration::from_millis(300);

    fn find(places: &FilePlaces, files: &[&str], patience: Duration) -> Vec<Answer> {
        let (answered, answer) = channel();
        places.find(files.iter().map(PathBuf::from).collect(), patience, move |places| answered.send(places).unwrap());
        answer.recv().unwrap()
    }

    /// What is called "stuck…" does not come back before this is dropped.
    #[derive(Debug, Default)]
    struct Stuck {
        asked: Arc<Mutex<Vec<PathBuf>>>,
        is_back: Arc<AtomicBool>,
    }

    impl Drop for Stuck {
        fn drop(&mut self) {
            self.is_back.store(true, Ordering::SeqCst);
        }
    }

    fn with_stuck_ones() -> (FilePlaces, Stuck) {
        let stuck = Stuck::default();
        let (asked, is_back) = (stuck.asked.clone(), stuck.is_back.clone());
        let places = FilePlaces::asking(move |file| {
            asked.lock().unwrap().push(file.to_owned());
            while file.to_string_lossy().starts_with("stuck") && !is_back.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(1));
            }
            Ok(Path::new("at").join(file))
        });
        (places, stuck)
    }

    fn at(file: &str) -> Answer {
        Ok(Path::new("at").join(file))
    }

    const NO_ANSWER: Answer = Err(FilePlaceNotFound::NoAnswerInTime);

    #[test]
    fn each_file_is_answered_for_in_its_place() {
        let folder = std::env::temp_dir().join(format!("diogenes-find-places-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("sub")).unwrap();
        let names: Vec<PathBuf> = (0..30).map(|number| folder.join(format!("{number}.zip"))).collect();
        for name in &names {
            std::fs::write(name, "x").unwrap();
        }
        let mut files = names.clone();
        files.push(folder.join("gone.zip"));
        files.push(folder.join("sub").join("..").join("3.zip"));
        // Twice in one request.
        files.push(names[3].clone());

        let places = FilePlaces::default();
        let (answered, answer) = channel();
        places.find(files, LONG, move |places| answered.send(places).unwrap());
        let found = answer.recv().unwrap();
        for (name, place) in names.iter().zip(&found) {
            assert_eq!(*place, Ok(resolved_place(name).unwrap()));
        }
        assert_eq!(found[30..], [Err(FilePlaceNotFound::NothingThere), found[3].clone(), found[3].clone()]);
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn what_the_system_refuses_is_said_in_its_words() {
        let places = FilePlaces::asking(|_| Err(io::Error::other("not for you")));
        assert_eq!(find(&places, &["a"], LONG), [Err(FilePlaceNotFound::Refused("not for you".to_owned()))]);
    }

    #[test]
    fn a_stuck_path_is_given_up_in_time_and_holds_up_no_other() {
        let (places, stuck) = with_stuck_ones();
        let began = Instant::now();
        let (answered, answer) = channel();
        places.find(vec!["stuck".into(), "a".into()], SHORT, move |places| answered.send((places, Instant::now())).unwrap());
        // Asked for later, and answered while the first is waited for still.
        assert_eq!(find(&places, &["b"], LONG), [at("b")]);
        let (places_found, ended) = answer.recv().unwrap();
        assert_eq!(places_found, [NO_ANSWER, at("a")], "and what is known by then is told");
        assert!(ended - began >= SHORT);

        // A thread is on it still, so that no other is sent after it, and nobody waits for it once more.
        let again = Instant::now();
        assert_eq!(find(&places, &["stuck"], SHORT), [NO_ANSWER]);
        assert!(again.elapsed() < SHORT);
        assert_eq!(stuck.asked.lock().unwrap().iter().filter(|file| file.as_os_str() == "stuck").count(), 1);
        drop(stuck);
    }

    /// It has not been out for long, so it may well come back: a second click is no reason to give up.
    #[test]
    fn a_path_that_was_asked_for_just_now_is_waited_for_with_the_first() {
        let (places, stuck) = with_stuck_ones();
        let (answered, answer) = channel();
        for _ in 0..2 {
            let answered = answered.clone();
            places.find(vec!["stuck".into()], LONG, move |places| answered.send(places).unwrap());
        }
        while stuck.asked.lock().unwrap().is_empty() {
            std::thread::yield_now();
        }
        let asked = stuck.asked.clone();
        drop(stuck);
        assert_eq!((answer.recv().unwrap(), answer.recv().unwrap()), (vec![at("stuck")], vec![at("stuck")]));
        assert_eq!(asked.lock().unwrap().len(), 1);
    }

    #[test]
    fn no_more_than_four_are_out_and_the_next_is_told_at_once() {
        let (places, stuck) = with_stuck_ones();
        let six = ["stuck 1", "stuck 2", "stuck 3", "stuck 4", "stuck 5", "a"];
        assert_eq!(find(&places, &six, SHORT), vec![NO_ANSWER; 6]);
        let asked = || {
            let mut asked = stuck.asked.lock().unwrap().clone();
            asked.sort();
            asked
        };
        assert_eq!(asked(), six[..4].iter().map(PathBuf::from).collect::<Vec<_>>());
        assert!(lock(&places.questions).waiting.is_empty(), "nobody wants to know of the others any more");

        // All four have been out for longer than anybody waits.
        let again = Instant::now();
        assert_eq!(find(&places, &["b"], SHORT), [NO_ANSWER]);
        assert!(again.elapsed() < SHORT);
        assert_eq!(asked().len(), 4, "and nobody was sent out");

        // The share is back.
        let asked = stuck.asked.clone();
        drop(stuck);
        while !lock(&places.questions).asked.is_empty() {
            std::thread::yield_now();
        }
        assert_eq!(find(&places, &["b"], LONG), [at("b")]);
        assert_eq!(asked.lock().unwrap().len(), 5);
    }

    /// Of many files each has its turn, though no more than four go out.
    #[test]
    fn many_files_take_their_turns() {
        let (most, out) = (Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)));
        let places = FilePlaces::asking({
            let (most, out) = (most.clone(), out);
            move |file| {
                most.fetch_max(out.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                std::thread::sleep(Duration::from_millis(2));
                out.fetch_sub(1, Ordering::SeqCst);
                Ok(file.to_owned())
            }
        });
        let names: Vec<String> = (0..60).map(|number| number.to_string()).collect();
        let names: Vec<&str> = names.iter().map(String::as_str).collect();
        assert_eq!(find(&places, &names, LONG), names.iter().map(|name| Ok(PathBuf::from(name))).collect::<Vec<_>>());
        assert_eq!(most.load(Ordering::SeqCst), 4);
    }
}
