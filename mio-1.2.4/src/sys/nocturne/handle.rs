use std::fmt;
use std::io;
use std::os::nocturne::io::{AsRawHandle, RawHandle};

use crate::io_source::IoSource;
use crate::{event, Interest, Registry, Token};

/// どの種類のハンドル（channel、アプリ、見張り、文書など。docs/nocturne-native-abi.md §1）でも `Poll` に
/// 載せる持ち主。
///
/// 読める（`Interest::READABLE`）は、取り出すものがある（`KABI_EVENT_RECEIVABLE`：メッセージ、データ、接続、
/// 見張りの変化）、アプリが終わった（`KABI_EVENT_APP_ENDED`）、`KABI_COMMIT_START` の保存の結果が出た
/// （`KABI_EVENT_SAVED`）、相手が去った（`KABI_EVENT_CLOSED`）。書ける（`Interest::WRITABLE`）は、送っても待たない
/// （`KABI_EVENT_SENDABLE`）か、相手が去った。
///
/// 知らせた準備は、その向きの I/O が `WouldBlock` を返すまで二度と知らせない。だからハンドルへの I/O は
/// `try_io` の中で行い、取るものが無くなったら `WouldBlock` を返す。
pub struct HandleSource<T> {
    inner: IoSource<T>,
}

impl<T: AsRawHandle> HandleSource<T> {
    /// `io` のハンドルを載せる持ち主。`io` が落ちる時にハンドルは閉じる。
    pub fn new(io: T) -> HandleSource<T> {
        HandleSource { inner: IoSource::new(io) }
    }

    /// 持っている値。
    pub fn get_ref(&self) -> &T {
        &self.inner
    }

    /// 持っている値。I/O は `try_io` で行う。
    pub fn get_mut(&mut self) -> &mut T {
        &mut self.inner
    }

    /// 持っている値を返す。登録は外れる。
    pub fn into_inner(self) -> T {
        self.inner.into_inner()
    }

    /// ハンドルへの I/O `f`。`f` が `WouldBlock` を返したら、知らせた準備を待ち行列へ戻す。
    pub fn try_io<F, R>(&self, f: F) -> io::Result<R>
    where
        F: FnOnce(&T) -> io::Result<R>,
    {
        self.inner.do_io(f)
    }
}

impl<T: AsRawHandle> event::Source for HandleSource<T> {
    fn register(&mut self, registry: &Registry, token: Token, interests: Interest) -> io::Result<()> {
        self.inner.register(registry, token, interests)
    }

    fn reregister(&mut self, registry: &Registry, token: Token, interests: Interest) -> io::Result<()> {
        self.inner.reregister(registry, token, interests)
    }

    fn deregister(&mut self, registry: &Registry) -> io::Result<()> {
        self.inner.deregister(registry)
    }
}

impl<T: AsRawHandle> AsRawHandle for HandleSource<T> {
    fn as_raw_handle(&self) -> RawHandle {
        self.inner.as_raw_handle()
    }
}

impl<T: fmt::Debug> fmt::Debug for HandleSource<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
