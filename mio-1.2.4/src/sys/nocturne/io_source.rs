//! 登録（`IoSource`）：知らせた準備を、その向きの I/O が `WouldBlock` を返すまで待ち行列から外す。
//!
//! 錠の順：`Inner::registrations` の後に `Registration::state`。`state` はカーネルの関心事の書換えの間
//! 持つ：書換えの順と `armed` の値を一致させるため。

use std::io;
use std::os::nocturne::io::{AsRawHandle, RawHandle};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};

use super::cvt;
use super::selector::{lock, Event, Events, Inner};
use crate::{Interest, Registry, Token};

/// 読む向き：取り出すものがある（メッセージ、データ、接続、アプリの終わり、保存の結果）か、相手が去った。
const READ_BITS: u32 =
    libc::KABI_EVENT_RECEIVABLE | libc::KABI_EVENT_APP_ENDED | libc::KABI_EVENT_SAVED | libc::KABI_EVENT_CLOSED;
/// 書く向き：送れるか、相手が去った（送りは誤りをすぐ返す）。
const WRITE_BITS: u32 = libc::KABI_EVENT_SENDABLE | libc::KABI_EVENT_CLOSED;

fn kernel_bits(interests: Interest) -> u32 {
    let mut bits = 0;
    if interests.is_readable() {
        bits |= READ_BITS;
    }
    if interests.is_writable() {
        bits |= WRITE_BITS;
    }
    bits
}

pub(super) struct Registration {
    key: u64,
    handle: RawHandle,
    state: Mutex<State>,
}

struct State {
    token: Token,
    /// 呼ぶ側の関心事（カーネルの bit）。
    wanted: u32,
    /// 待ち行列に今ある関心事。
    armed: u32,
}

impl Inner {
    /// 待ち行列の関心事を `bits` にする（0 は外す：カーネルは関心事 0 の見張りを持たない）。
    fn arm(&self, registration: &Registration, state: &mut State, bits: u32) -> io::Result<()> {
        if bits == state.armed {
            return Ok(());
        }
        let q = self.queue.as_raw_handle();
        let r = if bits == 0 {
            unsafe { libc::n_events_unwatch(q, registration.key) }
        } else {
            unsafe { libc::n_events_watch(q, registration.handle, bits, registration.key) }
        };
        // 番号が閉じた：カーネルの見張りはもう無い（§6）。
        if r == -(libc::KABI_ERR_NO_HANDLE as libc::n_result) {
            state.armed = 0;
            return Ok(());
        }
        cvt(r)?;
        state.armed = bits;
        Ok(())
    }

    fn register(&self, handle: RawHandle, token: Token, interests: Interest) -> io::Result<Arc<Registration>> {
        let key = self.next_key.fetch_add(1, Ordering::Relaxed);
        let registration = Arc::new(Registration {
            key,
            handle,
            state: Mutex::new(State { token, wanted: kernel_bits(interests), armed: 0 }),
        });
        // 表に入れてから見張る：見張りの最初の報告が表で見つかるように。
        lock(&self.registrations).insert(key, Arc::clone(&registration));
        let armed = {
            let mut state = lock(&registration.state);
            let wanted = state.wanted;
            self.arm(&registration, &mut state, wanted)
        };
        if let Err(e) = armed {
            lock(&self.registrations).remove(&key);
            return Err(e);
        }
        Ok(registration)
    }

    fn reregister(&self, registration: &Registration, token: Token, interests: Interest) -> io::Result<()> {
        let mut state = lock(&registration.state);
        state.token = token;
        state.wanted = kernel_bits(interests);
        let wanted = state.wanted;
        self.arm(registration, &mut state, wanted)
    }

    /// その向きの I/O が `WouldBlock` を返した：知らせた向きを待ち行列へ戻す。
    fn rearm(&self, registration: &Registration) -> io::Result<()> {
        let mut state = lock(&registration.state);
        let wanted = state.wanted;
        self.arm(registration, &mut state, wanted)
    }

    fn deregister(&self, registration: &Registration) -> io::Result<()> {
        lock(&self.registrations).remove(&registration.key);
        let mut state = lock(&registration.state);
        self.arm(registration, &mut state, 0)
    }

    /// 待ちが返した登録の事象：知らせた向きを外してから、呼ぶ側へ渡す。
    pub(super) fn tell(&self, e: &libc::kabi_event, events: &mut Events) -> io::Result<()> {
        // 外された登録の、同じ待ちで返った事象は捨てる。
        let Some(registration) = lock(&self.registrations).get(&e.token).cloned() else {
            return Ok(());
        };
        let mut state = lock(&registration.state);
        let mut told = 0;
        if e.events & READ_BITS != 0 {
            told |= READ_BITS;
        }
        if e.events & WRITE_BITS != 0 {
            told |= WRITE_BITS;
        }
        let rest = state.armed & !told;
        self.arm(&registration, &mut state, rest)?;
        events.push(Event { token: state.token, bits: e.events });
        Ok(())
    }
}

/// `IoSource` の登録。I/O が `WouldBlock` を返したら、知らせた向きを待ち行列へ戻す。
pub(crate) struct IoSourceState {
    registered: Option<(Arc<Inner>, Arc<Registration>)>,
}

impl IoSourceState {
    pub(crate) fn new() -> IoSourceState {
        IoSourceState { registered: None }
    }

    pub(crate) fn do_io<T, F, R>(&self, f: F, io: &T) -> io::Result<R>
    where
        F: FnOnce(&T) -> io::Result<R>,
    {
        let result = f(io);
        if let (Err(e), Some((selector, registration))) = (&result, &self.registered) {
            if e.kind() == io::ErrorKind::WouldBlock {
                selector.rearm(registration)?;
            }
        }
        result
    }

    pub(crate) fn register(
        &mut self,
        registry: &Registry,
        token: Token,
        interests: Interest,
        handle: RawHandle,
    ) -> io::Result<()> {
        if self.registered.is_some() {
            return Err(io::ErrorKind::AlreadyExists.into());
        }
        let selector = Arc::clone(&registry.selector().inner);
        let registration = selector.register(handle, token, interests)?;
        self.registered = Some((selector, registration));
        Ok(())
    }

    pub(crate) fn reregister(&mut self, token: Token, interests: Interest) -> io::Result<()> {
        match &self.registered {
            Some((selector, registration)) => selector.reregister(registration, token, interests),
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }

    pub(crate) fn deregister(&mut self) -> io::Result<()> {
        match self.registered.take() {
            Some((selector, registration)) => selector.deregister(&registration),
            None => Err(io::ErrorKind::NotFound.into()),
        }
    }
}

impl Drop for IoSourceState {
    fn drop(&mut self) {
        // 持ち主が落ちる：ハンドルはこの後に閉じ、カーネルの見張りもそこで終わる（§6）。表から外すのが
        // ここの仕事で、待ち行列の外しの失敗は残す先が無い。
        let _ = self.deregister();
    }
}
