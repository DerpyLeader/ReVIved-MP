//! Stalled-thread sampler (A106). When the title's main thread stops (its own watchdog then aborts 30 s
//! later, at 0x2215C35), nothing in our tick can say where it is stuck: the tick has returned. This samples
//! every other thread of the process from the status thread: where it is executing (as an RVA of the game
//! image when it is inside it) and the first return addresses on its stack that point into the image's code.
//! Read the RVAs with `tools/analysis/natdis.py near|func`.
//!
//! Nothing is allocated while a thread is suspended (it may hold the heap lock).

/// RVA range of the game image's code (1.0.2.1: .text ends below 0x6100000).
const CODE_END: usize = 0x0610_0000;

#[cfg(windows)]
mod imp {
    use super::CODE_END;

    #[repr(C)]
    struct ThreadEntry {
        size: u32,
        usage: u32,
        tid: u32,
        pid: u32,
        base_pri: i32,
        delta_pri: i32,
        flags: u32,
    }
    /// AMD64 `CONTEXT`: 0x4D0 bytes, 16-byte aligned. ContextFlags at 0x30, Rsp at 0x98, Rip at 0xF8.
    #[repr(C, align(16))]
    struct Context([u8; 0x4D0]);

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcessId() -> u32;
        fn GetCurrentThreadId() -> u32;
        fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> isize;
        fn Thread32First(snap: isize, entry: *mut ThreadEntry) -> i32;
        fn Thread32Next(snap: isize, entry: *mut ThreadEntry) -> i32;
        fn OpenThread(access: u32, inherit: i32, tid: u32) -> isize;
        fn SuspendThread(thread: isize) -> u32;
        fn ResumeThread(thread: isize) -> u32;
        fn GetThreadContext(thread: isize, context: *mut Context) -> i32;
        fn CloseHandle(handle: isize) -> i32;
    }

    const MAX_THREADS: usize = 128;
    const STACK_WORDS: usize = 384;

    pub fn sample(base: usize, mark_tid: u32) -> String {
        let mut tids = [0u32; MAX_THREADS];
        let mut n = 0;
        // SAFETY: plain Win32 calls with our own buffers.
        unsafe {
            let snap = CreateToolhelp32Snapshot(4, 0);
            if snap == -1 || snap == 0 {
                return "no thread snapshot".into();
            }
            let (pid, me) = (GetCurrentProcessId(), GetCurrentThreadId());
            let mut e = ThreadEntry { size: 28, usage: 0, tid: 0, pid: 0, base_pri: 0, delta_pri: 0, flags: 0 };
            if Thread32First(snap, &mut e) != 0 {
                loop {
                    if e.pid == pid && e.tid != me && n < MAX_THREADS {
                        tids[n] = e.tid;
                        n += 1;
                    }
                    e.size = 28;
                    if Thread32Next(snap, &mut e) == 0 {
                        break;
                    }
                }
            }
            CloseHandle(snap);
        }
        let in_code = |a: u64| (a as usize) >= base + 0x1000 && (a as usize) < base + CODE_END;
        let mut out = String::new();
        let (mut shown, mut outside) = (0, 0);
        let mut stack = [0u64; STACK_WORDS];
        for &tid in &tids[..n] {
            let (mut rip, mut got, mut words) = (0u64, false, 0usize);
            // SAFETY: the thread is suspended only between SuspendThread and ResumeThread, and nothing in
            // between allocates or takes a lock of ours.
            unsafe {
                let h = OpenThread(0x4A, 0, tid);
                if h == 0 {
                    continue;
                }
                if SuspendThread(h) != u32::MAX {
                    let mut c = Context([0; 0x4D0]);
                    c.0[0x30..0x34].copy_from_slice(&0x0010_0003u32.to_le_bytes());
                    if GetThreadContext(h, &mut c) != 0 {
                        rip = u64::from_le_bytes(c.0[0xF8..0x100].try_into().unwrap_or([0; 8]));
                        let rsp = u64::from_le_bytes(c.0[0x98..0xA0].try_into().unwrap_or([0; 8])) as usize;
                        got = true;
                        for len in [STACK_WORDS, 96, 24] {
                            let bytes = core::slice::from_raw_parts_mut(stack.as_mut_ptr().cast::<u8>(), len * 8);
                            if crate::game::mem::read_into(rsp, bytes) {
                                words = len;
                                break;
                            }
                        }
                    }
                    ResumeThread(h);
                }
                CloseHandle(h);
            }
            if !got {
                continue;
            }
            let frames: Vec<u64> = stack[..words].iter().copied().filter(|a| in_code(*a)).take(10).collect();
            if !in_code(rip) && frames.is_empty() {
                outside += 1;
                continue;
            }
            shown += 1;
            if shown > 40 {
                continue;
            }
            let at = if in_code(rip) { format!("img+{:#x}", rip as usize - base) } else { "outside".to_string() };
            let ret: Vec<String> = frames.iter().map(|a| format!("{:#x}", *a as usize - base)).collect();
            out.push_str(&format!(" t{tid}{}: at={at} ret=[{}];", if tid == mark_tid { "*" } else { "" }, ret.join(",")));
        }
        format!("threads={n} with_game_frames={shown} other={outside}{out}")
    }
}

/// One line: every thread that is in the game's code or has game return addresses on its stack.
/// `mark_tid` (the thread our tick first ran on) is starred.
pub fn sample(mark_tid: u32) -> String {
    #[cfg(windows)]
    {
        imp::sample(viper_rt::link::game_addr(0), mark_tid)
    }
    #[cfg(not(windows))]
    {
        let _ = (mark_tid, CODE_END);
        String::new()
    }
}
