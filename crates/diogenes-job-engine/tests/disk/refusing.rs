//! A kernel, or a file system, that does not do everything: the one that is here, with
//! some calls refused for one thread by a filter (seccomp). So what is tested is what the
//! engine does when told no, by the kernel and not by a double.

/// A call and what it answers instead of being made.
#[derive(Debug, Clone, Copy)]
pub struct Refused {
    pub call: libc::c_long,
    pub with: i32,
}

/// Runs `act` on a thread for which each of these is refused.
pub fn while_refusing<T: Send>(refused: &[Refused], act: impl FnOnce() -> T + Send) -> T {
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                refuse(refused);
                act()
            })
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
}

/// For this thread, and for good.
fn refuse(refused: &[Refused]) {
    let statement = |code: u32, value: u32| libc::sock_filter { code: code as u16, jt: 0, jf: 0, k: value };
    // The number of the call is the first word of what a filter is given.
    let mut program = vec![statement(libc::BPF_LD | libc::BPF_W | libc::BPF_ABS, 0)];
    for Refused { call, with } in refused {
        program.push(libc::sock_filter { jf: 1, ..statement(libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K, *call as u32) });
        program.push(statement(libc::BPF_RET | libc::BPF_K, libc::SECCOMP_RET_ERRNO | *with as u32));
    }
    program.push(statement(libc::BPF_RET | libc::BPF_K, libc::SECCOMP_RET_ALLOW));

    let program = libc::sock_fprog { len: program.len() as u16, filter: program.as_mut_ptr() };
    // SAFETY: the first takes numbers alone, and the second a program that is complete and
    // outlives the call, which copies it.
    unsafe {
        assert_eq!(libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0), 0);
        assert_eq!(libc::prctl(libc::PR_SET_SECCOMP, libc::SECCOMP_MODE_FILTER, &raw const program), 0, "{}", std::io::Error::last_os_error());
    }
}
