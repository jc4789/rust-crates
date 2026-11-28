//! Nocturne の jobserver：チャンネルの対に並ぶメッセージが札（docs/nocturne-native-abi.md §4）。札を取るのは
//! 端 `take` から受けること、返すのは端 `give` から送ること（`give` へ送ったものは `take` に届く）。カーネルに
//! チャンネルの名前は無いので、子へは二つの端を起動の引渡しの表のまだ空いた番号で渡し（std の
//! `CommandExt::pass_handle_next`）、環境の `--jobserver-auth=nocturne:<give>,<take>` がその番号を言う。子の中の
//! ハンドルの番号は表の番号そのもの。

use crate::FromEnvErrorInner;
use std::io;
use std::os::nocturne::process::CommandExt;
use std::process::Command;
use std::sync::Arc;
use std::thread::{Builder, JoinHandle};

/// 札のバイト（make と同じ）。
const TOKEN: u8 = b'|';
const PREFIX: &str = "nocturne:";

fn check(r: libc::n_result) -> io::Result<u64> {
    if r < 0 {
        Err(io::Error::from_raw_os_error((-r) as i32))
    } else {
        Ok(r as u64)
    }
}

/// チャンネルの対の二つの端（ハンドルの番号）。
fn channel_pair() -> io::Result<[i32; 2]> {
    let mut other = libc::n_channel { handle: -1 };
    let mut first = libc::n_channel { handle: -1 };
    check(unsafe { libc::n_channel_pair(&mut other, &mut first) })?;
    Ok([first.handle, other.handle])
}

fn close(h: i32) {
    unsafe { libc::n_handle_close(libc::n_handle { handle: h }) };
}

fn channel(h: i32) -> libc::n_channel {
    libc::n_channel { handle: h }
}

/// Nocturne にハンドルの写しは無い。new が作った対はその Client が閉じる。起動で来た対はアプリの終わりまで
/// 開いたままにする：from_env は何度呼んでもよく、どの Client もそれを閉じない。
#[derive(Debug)]
pub struct Client {
    give: i32,
    take: i32,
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
        let Some((give, take)) = s.strip_prefix(PREFIX).and_then(|rest| rest.split_once(',')) else {
            return Err(FromEnvErrorInner::CannotParse(format!(
                "`{PREFIX}<give>,<take>` のはずが `{s}`"
            )));
        };
        let parse = |n: &str| {
            n.parse::<i32>()
                .map_err(|e| FromEnvErrorInner::CannotParse(format!("ハンドルの番号 `{n}`：{e}")))
        };
        let (give, take) = (parse(give)?, parse(take)?);
        for h in [give, take] {
            if unsafe { libc::n_handle_kind(libc::n_handle { handle: h }) } != libc::N_KIND_CHANNEL.0 as libc::n_result {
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
        let mut byte = TOKEN;
        let mut attached = libc::n_handle { handle: -1 };
        let r = unsafe {
            libc::n_channel_receive(
                channel(self.take),
                &mut byte,
                1,
                &mut attached,
                libc::n_channel_receive_options::DISCARD,
            )
        };
        if r == -(libc::N_ERR_NOT_READY as libc::n_result) {
            return Ok(None);
        }
        if attached.handle >= 0 {
            close(attached.handle);
        }
        let n = check(r)?;
        Ok(Some(Acquired {
            byte: if n == 0 { TOKEN } else { byte },
        }))
    }

    pub fn acquire(&self) -> io::Result<Acquired> {
        loop {
            if let Some(acquired) = self.receive()? {
                return Ok(acquired);
            }
            check(unsafe { libc::n_channel_wait(channel(self.take), libc::N_CLOCK_NEVER) })?;
        }
    }

    pub fn try_acquire(&self) -> io::Result<Option<Acquired>> {
        self.receive()
    }

    pub fn release(&self, data: Option<&Acquired>) -> io::Result<()> {
        let byte = data.map_or(TOKEN, |a| a.byte);
        check(unsafe { libc::n_channel_send(channel(self.give), &byte, 1, libc::n_handle { handle: -1 }) }).map(|_| ())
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

/// 助けのスレッドは札と止めの知らせの両方をイベント待ち行列で待つ。
#[derive(Debug)]
pub struct Helper {
    thread: JoinHandle<()>,
    stop: i32,
}

const STOP_EVENT: u64 = 0;
const TOKEN_EVENT: u64 = 1;

/// 札か止めの知らせを待つ。止めなら None。
fn wait_token(queue: libc::n_events, client: &Client) -> io::Result<Option<Acquired>> {
    loop {
        let mut event = libc::n_notification { token: 0, events: libc::n_event(0), reserved: 0, time: 0 };
        check(unsafe { libc::n_events_wait(queue, &mut event, 1, libc::N_CLOCK_NEVER) })?;
        if event.token == STOP_EVENT {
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
    let mut queue = libc::n_events { handle: -1 };
    let receivable = libc::n_event::RECEIVABLE;
    let watched = check(unsafe { libc::n_events_create(&mut queue) }).and_then(|_| {
        check(unsafe { libc::n_events_watch(queue, libc::n_handle { handle: stopped }, receivable, STOP_EVENT) })?;
        let take = libc::n_handle { handle: client.inner.take };
        check(unsafe { libc::n_events_watch(queue, take, receivable, TOKEN_EVENT) })
    });
    if let Err(e) = watched {
        close(stop);
        close(stopped);
        if queue.handle >= 0 {
            close(queue.handle);
        }
        return Err(e);
    }
    let thread = Builder::new().spawn(move || {
        state.for_each_request(|_| match wait_token(queue, &client.inner) {
            Ok(Some(data)) => f(Ok(crate::Acquired {
                client: client.inner.clone(),
                data,
                disabled: false,
            })),
            Ok(None) => {}
            Err(e) => f(Err(e)),
        });
        close(queue.handle);
        close(stopped);
    })?;
    Ok(Helper { thread, stop })
}

impl Helper {
    pub fn join(self) {
        // 札を待っているスレッドを止めの知らせで起こす。要求を待っているなら、もう producer_done を見て去る。
        let byte = 0u8;
        unsafe {
            libc::n_channel_send(channel(self.stop), &byte, 1, libc::n_handle { handle: -1 });
        }
        drop(self.thread.join());
        close(self.stop);
    }
}
