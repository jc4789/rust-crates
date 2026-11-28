//! 待ち行列（docs/nocturne-native-abi.md §6）の上の `Selector` と `Waker`。登録は `io_source`。
//!
//! カーネルの報告はレベル：準備ができたままのハンドルは毎回の待ちで報告される。mio の約束は、知らせた
//! 準備を、その向きの I/O が `WouldBlock` を返すまで二度と知らせないこと（tokio はそれを前提に、知らせが
//! 無い間は眠る）。だから知らせた向きの関心事は、知らせた時に待ち行列から外し（`disarm`）、その向きの
//! I/O が `WouldBlock` を返した時（`IoSourceState::do_io`）に戻す（`rearm`）。外す向きの判定はカーネルの
//! 報告の bit で行い、外すのは呼ぶ側へ事象を返す前：呼ぶ側の後の `WouldBlock` は必ず外した後に戻す。
//!
//! カーネルの token は登録ごとの番号（1 から）。mio の `Token` は登録の中に持つ：同じ `Token` の登録が
//! 二つあっても、`n_events_unwatch` が token の全部を外すことで互いを消さないため。0 は `Waker` の
//! channel。

#[cfg(any(feature = "net", feature = "os-ext"))]
use std::collections::HashMap;
use std::os::nocturne::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
#[cfg(any(feature = "net", feature = "os-ext"))]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use std::{fmt, io};

use super::cvt;
#[cfg(any(feature = "net", feature = "os-ext"))]
use super::io_source::Registration;
use crate::Token;

/// `Waker` の channel のカーネルの token。
const WAKER: u64 = 0;
/// 一回の待ちが返す事象の最多（§6）。
const BATCH: usize = 64;

pub(super) fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// 新しい開いたハンドルの持ち主（負の結果は誤り）。
fn owned(r: libc::n_handle) -> io::Result<OwnedHandle> {
    let h = cvt(r.into())? as RawHandle;
    // SAFETY: 呼出しが開いたハンドルで、ほかに持ち主は無い。
    Ok(unsafe { OwnedHandle::from_raw_handle(h) })
}

pub(crate) struct Selector {
    pub(super) inner: Arc<Inner>,
}

pub(super) struct Inner {
    pub(super) queue: OwnedHandle,
    #[cfg(all(debug_assertions, any(feature = "net", feature = "os-ext")))]
    id: usize,
    #[cfg(any(feature = "net", feature = "os-ext"))]
    pub(super) next_key: AtomicU64,
    #[cfg(any(feature = "net", feature = "os-ext"))]
    pub(super) registrations: Mutex<HashMap<u64, Arc<Registration>>>,
    /// `Waker` の channel の対：送る端と、待ち行列が見張る受ける端。
    wake_send: OwnedHandle,
    wake_receive: OwnedHandle,
    waker_token: Mutex<Option<Token>>,
    /// 受ける端に、まだ取っていない起こしがある：起こしを一つの事象にまとめる。
    wake_pending: AtomicBool,
}

impl Selector {
    pub(crate) fn new() -> io::Result<Selector> {
        let queue = owned(unsafe { libc::n_events_create() })?;
        let mut ends = [0 as libc::n_handle; 2];
        cvt(unsafe { libc::n_channel_pair(ends.as_mut_ptr()) })?;
        // SAFETY: n_channel_pair が開いた二つのハンドルで、ほかに持ち主は無い。
        let (wake_send, wake_receive) =
            unsafe { (OwnedHandle::from_raw_handle(ends[0]), OwnedHandle::from_raw_handle(ends[1])) };
        cvt(unsafe {
            libc::n_events_watch(
                queue.as_raw_handle(),
                wake_receive.as_raw_handle(),
                libc::KABI_EVENT_RECEIVABLE,
                WAKER,
            )
        })?;
        Ok(Selector {
            inner: Arc::new(Inner {
                queue,
                #[cfg(all(debug_assertions, any(feature = "net", feature = "os-ext")))]
                id: {
                    static NEXT_ID: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
                    NEXT_ID.fetch_add(1, Ordering::Relaxed)
                },
                #[cfg(any(feature = "net", feature = "os-ext"))]
                next_key: AtomicU64::new(1),
                #[cfg(any(feature = "net", feature = "os-ext"))]
                registrations: Mutex::new(HashMap::new()),
                wake_send,
                wake_receive,
                waker_token: Mutex::new(None),
                wake_pending: AtomicBool::new(false),
            }),
        })
    }

    pub(crate) fn try_clone(&self) -> io::Result<Selector> {
        Ok(Selector { inner: Arc::clone(&self.inner) })
    }

    #[cfg(all(debug_assertions, any(feature = "net", feature = "os-ext")))]
    pub(crate) fn id(&self) -> usize {
        self.inner.id
    }

    pub(crate) fn select(&self, events: &mut Events, timeout: Option<Duration>) -> io::Result<()> {
        events.clear();
        let deadline = match timeout.and_then(|t| u64::try_from(t.as_nanos()).ok()) {
            None => libc::KABI_CLOCK_NEVER,
            Some(ns) => unsafe { libc::n_clock_after(ns) },
        };
        let mut got = [libc::kabi_event::default(); BATCH];
        let max = events.capacity().clamp(1, BATCH);
        let n = cvt(unsafe {
            libc::n_events_wait(self.inner.queue.as_raw_handle(), got.as_mut_ptr(), max, deadline)
        })? as usize;
        for e in &got[..n] {
            if e.token == WAKER {
                self.inner.take_wakes()?;
                if let Some(token) = *lock(&self.inner.waker_token) {
                    events.push(Event { token, bits: libc::KABI_EVENT_RECEIVABLE });
                }
                continue;
            }
            #[cfg(any(feature = "net", feature = "os-ext"))]
            self.inner.tell(e, events)?;
        }
        Ok(())
    }
}

impl Inner {
    /// `Waker` の起こしを全部取る。印を先に下ろす：後の起こしは新しいメッセージを送り、次の待ちが見る。
    fn take_wakes(&self) -> io::Result<()> {
        self.wake_pending.store(false, Ordering::SeqCst);
        loop {
            let r = unsafe {
                libc::n_channel_receive(
                    self.wake_receive.as_raw_handle(),
                    std::ptr::null_mut(),
                    0,
                    libc::KABI_CHANNEL_DISCARD as i32,
                    std::ptr::null_mut(),
                )
            };
            if r == -(libc::KABI_ERR_NOT_READY as libc::n_result) {
                return Ok(());
            }
            cvt(r)?;
        }
    }
}

impl fmt::Debug for Selector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Selector").field("queue", &self.inner.queue).finish()
    }
}

/// 別のスレッドから `Poll::poll` を起こす：`Waker` の channel へ一つのメッセージ。
#[derive(Debug)]
pub(crate) struct Waker {
    selector: Selector,
}

impl Waker {
    pub(crate) fn new(selector: &Selector, token: Token) -> io::Result<Waker> {
        *lock(&selector.inner.waker_token) = Some(token);
        Ok(Waker { selector: selector.try_clone()? })
    }

    pub(crate) fn wake(&self) -> io::Result<()> {
        let inner = &self.selector.inner;
        if inner.wake_pending.swap(true, Ordering::SeqCst) {
            return Ok(());
        }
        let byte = [0u8];
        let r = unsafe { libc::n_channel_send(inner.wake_send.as_raw_handle(), byte.as_ptr().cast(), 1, -1) };
        if r < 0 {
            inner.wake_pending.store(false, Ordering::SeqCst);
        }
        cvt(r).map(|_| ())
    }
}

impl Drop for Waker {
    fn drop(&mut self) {
        *lock(&self.selector.inner.waker_token) = None;
    }
}

/// 一つの報告：登録の `Token` と、カーネルが報告した bit（`KABI_EVENT_*`）。
#[derive(Clone, Copy)]
pub(crate) struct Event {
    pub(super) token: Token,
    pub(super) bits: u32,
}

pub(crate) type Events = Vec<Event>;

pub(crate) mod event {
    use std::fmt;

    use crate::sys::Event;
    use crate::Token;

    pub(crate) fn token(event: &Event) -> Token {
        event.token
    }

    pub(crate) fn is_readable(event: &Event) -> bool {
        event.bits & (libc::KABI_EVENT_RECEIVABLE | libc::KABI_EVENT_APP_ENDED | libc::KABI_EVENT_SAVED) != 0
    }

    pub(crate) fn is_writable(event: &Event) -> bool {
        event.bits & libc::KABI_EVENT_SENDABLE != 0
    }

    /// カーネルは誤りを事象で言わない：誤りは呼出しの結果（`tcp_result` など）で返る。
    pub(crate) fn is_error(_: &Event) -> bool {
        false
    }

    /// `KABI_EVENT_CLOSED`：相手が去った（channel の相手の端、終わった TCP の接続）。両方の向きが終わる。
    pub(crate) fn is_read_closed(event: &Event) -> bool {
        event.bits & libc::KABI_EVENT_CLOSED != 0
    }

    pub(crate) fn is_write_closed(event: &Event) -> bool {
        event.bits & libc::KABI_EVENT_CLOSED != 0
    }

    pub(crate) fn is_priority(_: &Event) -> bool {
        false
    }

    pub(crate) fn is_aio(_: &Event) -> bool {
        false
    }

    pub(crate) fn is_lio(_: &Event) -> bool {
        false
    }

    pub(crate) fn debug_details(f: &mut fmt::Formatter<'_>, event: &Event) -> fmt::Result {
        fn check_flag(got: &u32, want: &u32) -> bool {
            got & want != 0
        }
        debug_detail!(
            EventsDetails(u32),
            check_flag,
            libc::KABI_EVENT_RECEIVABLE,
            libc::KABI_EVENT_SENDABLE,
            libc::KABI_EVENT_CLOSED,
            libc::KABI_EVENT_APP_ENDED,
            libc::KABI_EVENT_SAVED,
        );
        f.debug_struct("nocturne_event")
            .field("token", &event.token)
            .field("events", &EventsDetails(event.bits))
            .finish()
    }
}
