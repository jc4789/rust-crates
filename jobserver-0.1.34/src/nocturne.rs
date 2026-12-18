//! Nocturne の jobserver：チャンネルの対に並ぶ `NFrame` が札（docs/nocturne-native-abi.md §4）。
//! 札を取るのは端 `take` から受けること、返すのは端 `give` から送ること（`give` へ送ったものは `take` に届く）。
//! 子へは二つの端を起動の引渡しの表で渡し（std の `CommandExt::pass_handle_next`）、環境の
//! `--jobserver-auth=nocturne:<give>,<take>` がその番号を言う。子はその番号を `STD_LAUNCH_SCHEMA` の
//! `passed` 配列から `n_handle` へ解決する。

use crate::FromEnvErrorInner;
use core::mem::size_of;
use core::ptr;
use std::io;
use std::os::nocturne::process::CommandExt;
use std::process::Command;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};

/// 札のバイト（make と同じ）。
const TOKEN: u8 = b'|';
const PREFIX: &str = "nocturne:";

/// jobserver の札 1 通を運ぶ `NFrame` スキーマ。
const JOBSERVER_TOKEN_SCHEMA: libc::n_schema = libc::n_schema {
    lo: 0x4a4f_4253_544f_4b4e,
    hi: 0x0000_0001_6e6f_6374,
};

/// `std::sys::pal::nocturne::STD_LAUNCH_SCHEMA` と同一の起動スキーマ。
const STD_LAUNCH_SCHEMA: libc::n_schema = libc::n_schema {
    lo: 0x7374_645f_6c61_756e,
    hi: 0x6368_5f76_315f_6e6f,
};

#[repr(C)]
#[derive(Copy, Clone)]
struct StdLaunchPayload {
    args: libc::n_frame_slice,
    env: libc::n_frame_slice,
    cwd: libc::n_frame_slice,
    stdin_idx: u64,
    stdout_idx: u64,
    stderr_idx: u64,
    passed: libc::n_frame_slice,
}

#[repr(C)]
#[derive(Copy, Clone)]
struct TokenFrame {
    head: libc::n_frame,
    byte: u64,
}

fn check(r: libc::n_result) -> io::Result<u64> {
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r) as i32))
    } else {
        Ok(r as u64)
    }
}

fn current_job() -> libc::n_handle {
    let sf = unsafe { libc::n_process_startup() };
    if sf.is_null() { 0 } else { unsafe { (*sf).job } }
}

fn n_text_cstr(bytes: &[u8]) -> libc::n_text {
    libc::n_text {
        utf8_ptr: bytes.as_ptr(),
        byte_len: bytes.len().saturating_sub(1) as u64,
    }
}

/// チャンネルの対の二つの端（64 bit `n_handle`）。
fn channel_pair() -> io::Result<[libc::n_handle; 2]> {
    let mut a: libc::n_handle = 0;
    let mut b: libc::n_handle = 0;
    check(unsafe { libc::n_channel_create(current_job(), &mut a, &mut b) })?;
    Ok([a, b])
}

fn close(h: libc::n_handle) {
    if h != 0 {
        unsafe { libc::n_handle_close(h) };
    }
}

fn is_channel_handle(h: libc::n_handle) -> bool {
    if h == 0 {
        return false;
    }
    let mut buf = [0u64; 32];
    let frame = buf.as_mut_ptr().cast::<libc::n_frame>();
    let bytes = (buf.len() * size_of::<u64>()) as u64;
    let r = unsafe { libc::n_handle_query(h, n_text_cstr(libc::N_QUERY_TYPE), frame, bytes) };
    if r < 0 {
        return false;
    }
    unsafe {
        if !libc::n_frame_fits(frame, bytes)
            || !libc::n_frame_is(frame, libc::N_TYPE_SCHEMA)
            || (*frame).payload_bytes < size_of::<libc::n_type_answer>() as u64
        {
            return false;
        }
        let ans = &*libc::n_frame_payload(frame).cast::<libc::n_type_answer>();
        if !libc::n_frame_slice_fits(frame, ans.name, 1) {
            return false;
        }
        let name = libc::n_frame_text(frame, ans.name);
        let expected = &libc::N_TYPE_CHANNEL[..libc::N_TYPE_CHANNEL.len() - 1];
        if name.byte_len as usize != expected.len() || name.utf8_ptr.is_null() {
            return false;
        }
        core::slice::from_raw_parts(name.utf8_ptr, name.byte_len as usize) == expected
    }
}

fn resolve_passed_handle(slot: u64) -> Option<libc::n_handle> {
    unsafe {
        let sf = libc::n_process_startup();
        if sf.is_null() {
            return None;
        }
        let sf = &*sf;
        if sf.frame.is_null()
            || !libc::n_frame_fits(sf.frame, sf.frame_bytes)
            || !libc::n_frame_is(sf.frame, STD_LAUNCH_SCHEMA)
            || (*sf.frame).payload_bytes < size_of::<StdLaunchPayload>() as u64
            || sf.handles.is_null()
        {
            return None;
        }
        let p = &*libc::n_frame_payload(sf.frame).cast::<StdLaunchPayload>();
        let arr = libc::n_frame_array(sf.frame, p.passed, size_of::<[u64; 2]>() as u64);
        if arr.is_null() {
            return None;
        }
        let pairs = core::slice::from_raw_parts(arr.cast::<[u64; 2]>(), p.passed.count as usize);
        for &[num, idx] in pairs {
            if num == slot && idx != 0 && idx <= sf.handle_count {
                let h = *sf.handles.add((idx - 1) as usize);
                if h != 0 {
                    return Some(h);
                }
            }
        }
        None
    }
}

fn send_token(ch: libc::n_handle, byte: u8) -> io::Result<()> {
    let frame = TokenFrame {
        head: unsafe { libc::n_frame_head(JOBSERVER_TOKEN_SCHEMA, size_of::<u64>() as u64, 0) },
        byte: byte as u64,
    };
    check(unsafe {
        libc::n_channel_send(ch, &raw const frame.head, size_of::<TokenFrame>() as u64)
    })
    .map(|_| ())
}

fn create_cq() -> io::Result<libc::n_handle> {
    let mut cq: libc::n_handle = 0;
    check(unsafe {
        libc::n_object_create(
            n_text_cstr(libc::N_TYPE_COMPLETION_QUEUE),
            current_job(),
            ptr::null(),
            &mut cq,
        )
    })?;
    Ok(cq)
}

/// new が作った対はその Client が閉じる。起動で来た対はアプリの終わりまで開いたままにする。
#[derive(Debug)]
pub struct Client {
    give: libc::n_handle,
    take: libc::n_handle,
    owned: bool,
}

#[derive(Debug)]
pub struct Acquired {
    byte: u8,
}

impl Drop for Client {
    fn drop(&mut self) {
        if self.owned {
            close(self.give);
            close(self.take);
        }
    }
}

impl Client {
    pub fn new(limit: usize) -> io::Result<Client> {
        let [give, take] = channel_pair()?;
        let client = Client {
            give,
            take,
            owned: true,
        };
        for _ in 0..limit {
            client.release(None)?;
        }
        Ok(client)
    }

    pub(crate) unsafe fn open(s: &str, _check_pipe: bool) -> Result<Client, FromEnvErrorInner> {
        let Some((give_s, take_s)) = s.strip_prefix(PREFIX).and_then(|rest| rest.split_once(',')) else {
            return Err(FromEnvErrorInner::CannotParse(format!(
                "`{PREFIX}<give>,<take>` のはずが `{s}`"
            )));
        };
        let parse = |n: &str| {
            n.parse::<u64>()
                .map_err(|e| FromEnvErrorInner::CannotParse(format!("ハンドルの番号 `{n}`：{e}")))
        };
        let (give_slot, take_slot) = (parse(give_s)?, parse(take_s)?);
        let give = resolve_passed_handle(give_slot).ok_or_else(|| {
            FromEnvErrorInner::CannotParse(format!("引き渡し番号 {give_slot} のハンドルが無い"))
        })?;
        let take = resolve_passed_handle(take_slot).ok_or_else(|| {
            FromEnvErrorInner::CannotParse(format!("引き渡し番号 {take_slot} のハンドルが無い"))
        })?;
        for h in [give, take] {
            if !is_channel_handle(h) {
                return Err(FromEnvErrorInner::CannotParse(format!(
                    "ハンドル {h} はチャンネルの端ではない"
                )));
            }
        }
        Ok(Client {
            give,
            take,
            owned: false,
        })
    }

    /// 札を一つ受ける。無い時は None。
    fn receive(&self) -> io::Result<Option<Acquired>> {
        let mut frame = TokenFrame {
            head: libc::n_frame::default(),
            byte: TOKEN as u64,
        };
        let r = unsafe {
            libc::n_channel_receive(
                self.take,
                &raw mut frame.head,
                size_of::<TokenFrame>() as u64,
                libc::N_CHANNEL_DISCARD,
            )
        };
        if r == -(libc::N_ERR_NOT_READY as libc::n_result) {
            return Ok(None);
        }
        let n = check(r)?;
        let byte = if n >= size_of::<TokenFrame>() as u64 {
            frame.byte as u8
        } else {
            TOKEN
        };
        Ok(Some(Acquired { byte }))
    }

    pub fn acquire(&self) -> io::Result<Acquired> {
        if let Some(acquired) = self.receive()? {
            return Ok(acquired);
        }
        let cq = create_cq()?;
        let res = (|| {
            check(unsafe { libc::n_handle_watch(self.take, libc::N_CHANNEL_RECEIVABLE, cq, 1) })?;
            loop {
                if let Some(acquired) = self.receive()? {
                    return Ok(acquired);
                }
                let mut comp = libc::n_completion::default();
                check(unsafe { libc::n_cq_wait(cq, &mut comp, 1, 1, libc::N_CLOCK_NEVER) })?;
            }
        })();
        close(cq);
        res
    }

    pub fn try_acquire(&self) -> io::Result<Option<Acquired>> {
        self.receive()
    }

    pub fn release(&self, data: Option<&Acquired>) -> io::Result<()> {
        let byte = data.map_or(TOKEN, |a| a.byte);
        send_token(self.give, byte)
    }

    /// チャンネルは待っているメッセージの数を言わない。
    pub fn available(&self) -> io::Result<usize> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "Nocturne のチャンネルは待っている札の数を言わない",
        ))
    }

    /// 二つの端を子の空いた番号へ渡し、子から見た形 `nocturne:<give>,<take>` を答える。
    pub fn configure(&self, cmd: &mut Command) -> String {
        // SAFETY: 二つのハンドルは self が生きる間（起動で来た対はアプリの終わりまで）開いている。
        let (give, take) = unsafe { (cmd.pass_handle_next(self.give), cmd.pass_handle_next(self.take)) };
        format!("{PREFIX}{give},{take}")
    }
}

/// 助けのスレッドは札と止めの知らせの両方を完了キュー（completion_queue）で待つ。
#[derive(Debug)]
pub struct Helper {
    thread: JoinHandle<()>,
    stop: libc::n_handle,
}

const STOP_EVENT: u64 = 0;
const TOKEN_EVENT: u64 = 1;

/// 札か止めの知らせを待つ。止めなら None。
fn wait_token(cq: libc::n_handle, client: &Client) -> io::Result<Option<Acquired>> {
    loop {
        if let Some(acquired) = client.try_acquire()? {
            return Ok(Some(acquired));
        }
        let mut comp = libc::n_completion::default();
        check(unsafe { libc::n_cq_wait(cq, &mut comp, 1, 1, libc::N_CLOCK_NEVER) })?;
        if comp.key == STOP_EVENT {
            return Ok(None);
        }
        // ほかのアプリが先に取ったなら、また待つ。
        if let Some(acquired) = client.try_acquire()? {
            return Ok(Some(acquired));
        }
    }
}

pub(crate) fn spawn_helper(
    client: crate::Client,
    state: Arc<super::HelperState>,
    mut f: Box<dyn FnMut(io::Result<crate::Acquired>) + Send>,
) -> io::Result<Helper> {
    let [stop, stopped] = channel_pair()?;
    let cq = match create_cq() {
        Ok(cq) => cq,
        Err(e) => {
            close(stop);
            close(stopped);
            return Err(e);
        }
    };
    let watched = (|| {
        check(unsafe { libc::n_handle_watch(stopped, libc::N_CHANNEL_RECEIVABLE, cq, STOP_EVENT) })?;
        check(unsafe {
            libc::n_handle_watch(client.inner.take, libc::N_CHANNEL_RECEIVABLE, cq, TOKEN_EVENT)
        })
    })();
    if let Err(e) = watched {
        close(stop);
        close(stopped);
        close(cq);
        return Err(e);
    }
    let thread = Builder::new().spawn(move || {
        state.for_each_request(|_| match wait_token(cq, &client.inner) {
            Ok(Some(data)) => f(Ok(crate::Acquired {
                client: client.inner.clone(),
                data,
                disabled: false,
            })),
            Ok(None) => {}
            Err(e) => f(Err(e)),
        });
        close(cq);
        close(stopped);
    })?;
    Ok(Helper { thread, stop })
}

impl Helper {
    pub fn join(self) {
        // 札を待っているスレッドを止めの知らせで起こす。
        let _ = send_token(self.stop, 0);
        drop(self.thread.join());
        close(self.stop);
    }
}
