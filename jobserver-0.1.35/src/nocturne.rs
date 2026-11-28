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

fn channel_pair() -> io::Result<[libc::n_handle; 2]> {
    let mut pair: [libc::n_handle; 2] = [-1, -1];
    check(unsafe { libc::n_channel_pair(pair.as_mut_ptr()) })?;
    Ok(pair)
}

/// Nocturne にハンドルの写しは無い。new が作った対はその Client が閉じる。起動で来た対はアプリの終わりまで
/// 開いたままにする：from_env は何度呼んでもよく、どの Client もそれを閉じない。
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
            unsafe {
                libc::n_handle_close(self.give);
                libc::n_handle_close(self.take);
            }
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
            n.parse::<libc::n_handle>()
                .map_err(|e| FromEnvErrorInner::CannotParse(format!("ハンドルの番号 `{n}`：{e}")))
        };
        let (give, take) = (parse(give)?, parse(take)?);
        for h in [give, take] {
            if unsafe { libc::n_handle_kind(h) } != libc::KABI_KIND_CHANNEL as libc::n_result {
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

    /// 札を一つ受ける。待たないなら、無い時は None。
    fn receive(&self, flags: libc::c_int) -> io::Result<Option<Acquired>> {
        let mut byte = TOKEN;
        let mut attached: libc::n_handle = -1;
        let r = unsafe {
            libc::n_channel_receive(self.take, (&mut byte as *mut u8).cast(), 1, flags, &mut attached)
        };
        if r == -(libc::KABI_ERR_NOT_READY as libc::n_result) {
            return Ok(None);
        }
        if attached >= 0 {
            unsafe { libc::n_handle_close(attached) };
        }
        let n = check(r)?;
        Ok(Some(Acquired {
            byte: if n == 0 { TOKEN } else { byte },
        }))
    }

    pub fn acquire(&self) -> io::Result<Acquired> {
        self.receive(libc::KABI_CHANNEL_WAIT as libc::c_int)?
            .ok_or_else(|| io::Error::new(io::ErrorKind::Other, "待つ受け取りが札を返さなかった"))
    }

    pub fn try_acquire(&self) -> io::Result<Option<Acquired>> {
        self.receive(0)
    }

    pub fn release(&self, data: Option<&Acquired>) -> io::Result<()> {
        let byte = data.map_or(TOKEN, |a| a.byte);
        check(unsafe { libc::n_channel_send(self.give, (&byte as *const u8).cast(), 1, -1) }).map(|_| ())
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
    stop: libc::n_handle,
}

const STOP_EVENT: u64 = 0;
const TOKEN_EVENT: u64 = 1;

/// 札か止めの知らせを待つ。止めなら None。
fn wait_token(queue: libc::n_handle, client: &Client) -> io::Result<Option<Acquired>> {
    loop {
        let mut event = libc::kabi_event::default();
        check(unsafe { libc::n_events_wait(queue, &mut event, 1, libc::KABI_CLOCK_NEVER) })?;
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
    let queue = unsafe { libc::n_events_create() };
    let watched = check(queue as libc::n_result).and_then(|_| {
        check(unsafe { libc::n_events_watch(queue, stopped, libc::KABI_EVENT_RECEIVABLE, STOP_EVENT) })?;
        check(unsafe { libc::n_events_watch(queue, client.inner.take, libc::KABI_EVENT_RECEIVABLE, TOKEN_EVENT) })
    });
    if let Err(e) = watched {
        unsafe {
            libc::n_handle_close(stop);
            libc::n_handle_close(stopped);
            if queue >= 0 {
                libc::n_handle_close(queue);
            }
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
        unsafe {
            libc::n_handle_close(queue);
            libc::n_handle_close(stopped);
        }
    })?;
    Ok(Helper { thread, stop })
}

impl Helper {
    pub fn join(self) {
        // 札を待っているスレッドを止めの知らせで起こす。要求を待っているなら、もう producer_done を見て去る。
        let byte = 0u8;
        unsafe {
            libc::n_channel_send(self.stop, (&byte as *const u8).cast(), 1, -1);
        }
        drop(self.thread.join());
        unsafe { libc::n_handle_close(self.stop) };
    }
}
