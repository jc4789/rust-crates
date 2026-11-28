//! 子のアプリを runtime の上で待つ（Nocturne）。
//!
//! 起動するのは std（`Command::spawn`）。終わりはアプリのハンドルが知らせる（イベントの app_ended、
//! docs/nocturne-native-abi.md §6）。管は channel の端（std の `sys::pipe`）で、一回の送りが一つの
//! メッセージになる（§4）：読む側はメッセージを流れとして読み、書く側は送っても待たない
//! （sendable）時だけ送る。`n_channel_send` には待たない送りが無く、受け手の溜めが credit に
//! 達すると待つので、送る前に別の待ち行列でその時の準備を見る。
//!
//! std の子と管は、ハンドルを渡す口（`IntoRawHandle`）を持たない。だから std の値を持ち主のまま持ち、
//! その番号を待ち行列に載せる。登録は持ち主より先に落とす（欄の順）。

use crate::io::interest::Interest;
use crate::io::{AsyncRead, AsyncWrite, PollEvented, ReadBuf};
use crate::process::kill::Kill;
use crate::process::SpawnedChild;

use mio::nocturne::HandleSource;
use std::fmt;
use std::future::Future;
use std::io;
use std::os::nocturne::io::{AsRawHandle, FromRawHandle, OwnedHandle, RawHandle};
use std::pin::Pin;
use std::process::{
    Child as StdChild, ChildStderr as StdChildStderr, ChildStdin as StdChildStdin,
    ChildStdout as StdChildStdout, ExitStatus, Stdio,
};
use std::task::{Context, Poll};

/// 一回の送りの大きさの上限：受け手の credit（§4 の 1 MiB）。
const SEND_MAX: usize = 1 << 20;

/// 待ち行列に載せる番号。持ち主は隣の std の値で、この値は閉じない。
#[derive(Debug)]
struct Number(RawHandle);

impl AsRawHandle for Number {
    fn as_raw_handle(&self) -> RawHandle {
        self.0
    }
}

fn cvt(r: libc::n_result) -> io::Result<u64> {
    if r < 0 {
        Err(io::Error::from_raw_os_error(-r as i32))
    } else {
        Ok(r as u64)
    }
}

fn channel(h: RawHandle) -> libc::n_channel {
    libc::n_channel { handle: h }
}

/// 次のメッセージを容量 `cap` の `data` へ受ける。添え物は管に要らないので閉じる。
fn receive_into(h: RawHandle, data: *mut u8, cap: usize, options: libc::n_channel_receive_options) -> libc::n_result {
    let mut attached = libc::n_handle { handle: -1 };
    let r = unsafe { libc::n_channel_receive(channel(h), data, cap, &mut attached, options) };
    if attached.handle >= 0 {
        unsafe { libc::n_handle_close(attached) };
    }
    r
}

fn would_block<T>() -> io::Result<T> {
    Err(io::ErrorKind::WouldBlock.into())
}

fn register(handle: RawHandle, interest: Interest) -> io::Result<PollEvented<HandleSource<Number>>> {
    PollEvented::new_with_interest(HandleSource::new(Number(handle)), interest)
}

pub(crate) struct Child {
    io: PollEvented<HandleSource<Number>>,
    child: StdChild,
}

impl fmt::Debug for Child {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Child").field("child", &self.child).finish()
    }
}

pub(crate) fn build_child(mut child: StdChild) -> io::Result<SpawnedChild> {
    let stdin = child.stdin.take().map(stdio).transpose()?;
    let stdout = child.stdout.take().map(stdio).transpose()?;
    let stderr = child.stderr.take().map(stdio).transpose()?;
    let io = register(child.as_raw_handle(), Interest::READABLE)?;
    Ok(SpawnedChild {
        child: Child { io, child },
        stdin,
        stdout,
        stderr,
    })
}

impl Child {
    pub(crate) fn id(&self) -> u32 {
        self.child.id()
    }

    pub(crate) fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }
}

impl Kill for Child {
    fn kill(&mut self) -> io::Result<()> {
        self.child.kill()
    }
}

impl Future for Child {
    type Output = io::Result<ExitStatus>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let io = &this.io;
        let child = &mut this.child;
        io.registration().poll_read_io(cx, || {
            io.try_io(|_| match child.try_wait()? {
                Some(status) => Ok(status),
                None => would_block(),
            })
        })
    }
}

/// std の管の端：読む側と書く側を、その種類の非同期の管にする。
pub(crate) trait PipeEnd {
    type Pipe;

    fn pipe(self) -> io::Result<Self::Pipe>;
}

impl PipeEnd for StdChildStdin {
    type Pipe = Writer;

    fn pipe(self) -> io::Result<Writer> {
        Writer::new(self)
    }
}

impl PipeEnd for StdChildStdout {
    type Pipe = Reader<StdChildStdout>;

    fn pipe(self) -> io::Result<Self::Pipe> {
        Reader::new(self)
    }
}

impl PipeEnd for StdChildStderr {
    type Pipe = Reader<StdChildStderr>;

    fn pipe(self) -> io::Result<Self::Pipe> {
        Reader::new(self)
    }
}

pub(crate) type ChildStdin = Writer;
pub(crate) type ChildStdout = Reader<StdChildStdout>;
pub(crate) type ChildStderr = Reader<StdChildStderr>;

pub(super) fn stdio<T: PipeEnd>(io: T) -> io::Result<T::Pipe> {
    io.pipe()
}

/// 読む側の管。
pub(crate) struct Reader<T> {
    io: PollEvented<HandleSource<Number>>,
    /// 読む側の場所に入らなかったメッセージの残り。
    carry: Vec<u8>,
    carry_at: usize,
    end: T,
}

impl<T: AsRawHandle + Into<Stdio>> Reader<T> {
    fn new(end: T) -> io::Result<Reader<T>> {
        let io = register(end.as_raw_handle(), Interest::READABLE)?;
        Ok(Reader {
            io,
            carry: Vec::new(),
            carry_at: 0,
            end,
        })
    }

    pub(super) fn into_stdio(self) -> io::Result<Stdio> {
        if self.carry_at < self.carry.len() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "管から取り出して読み残したバイトがあり、管を渡すと失う",
            ));
        }
        let Reader { io, end, .. } = self;
        io.into_inner()?;
        Ok(end.into())
    }
}

/// 次のメッセージを `buf` へ。入らないメッセージは丸ごと受けて残りを `carry` に置く。長さ 0 の
/// メッセージは何も運ばないので次を見る。相手が閉じて残りも無ければ 0。
fn receive(h: RawHandle, buf: &mut [u8], carry: &mut Vec<u8>, carry_at: &mut usize) -> io::Result<usize> {
    loop {
        let none = libc::n_channel_receive_options(0);
        let r = receive_into(h, buf.as_mut_ptr(), buf.len(), none);
        if r == -(libc::N_ERR_CLOSED as libc::n_result) {
            return Ok(0);
        }
        // 無ければ not_ready（WouldBlock）。
        let size = cvt(r)? as usize;
        if size > buf.len() {
            // 受けずに大きさだけが返った。読み手はこの値だけなので、測ったメッセージはそのまま次にある。
            let mut whole = vec![0u8; size];
            let got = cvt(receive_into(h, whole.as_mut_ptr(), size, none))? as usize;
            whole.truncate(got);
            let n = buf.len().min(got);
            buf[..n].copy_from_slice(&whole[..n]);
            *carry = whole;
            *carry_at = n;
            return Ok(n);
        }
        if size != 0 {
            return Ok(size);
        }
    }
}

impl<T: AsRawHandle + Unpin> AsyncRead for Reader<T> {
    fn poll_read(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &mut ReadBuf<'_>) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        if buf.remaining() == 0 {
            return Poll::Ready(Ok(()));
        }
        if this.carry_at < this.carry.len() {
            let n = buf.remaining().min(this.carry.len() - this.carry_at);
            buf.put_slice(&this.carry[this.carry_at..this.carry_at + n]);
            this.carry_at += n;
            if this.carry_at == this.carry.len() {
                this.carry.clear();
                this.carry_at = 0;
            }
            return Poll::Ready(Ok(()));
        }
        let h = this.end.as_raw_handle();
        let io = &this.io;
        let (carry, carry_at) = (&mut this.carry, &mut this.carry_at);
        let target = buf.initialize_unfilled();
        let n = match io
            .registration()
            .poll_read_io(cx, || io.try_io(|_| receive(h, target, carry, carry_at)))
        {
            Poll::Ready(Ok(n)) => n,
            Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
            Poll::Pending => return Poll::Pending,
        };
        buf.advance(n);
        Poll::Ready(Ok(()))
    }
}

impl<T: fmt::Debug> fmt::Debug for Reader<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Reader").field("end", &self.end).finish()
    }
}

/// 書く側の管。`poll_shutdown` で閉じる：相手の読みは終わり（0）になる。
pub(crate) struct Writer {
    open: Option<Writing>,
}

struct Writing {
    io: PollEvented<HandleSource<Number>>,
    /// 送っても待たないか（sendable）を、待たずに見るイベントキュー。
    probe: OwnedHandle,
    end: StdChildStdin,
}

fn closed() -> io::Error {
    io::Error::new(io::ErrorKind::BrokenPipe, "子の標準入力の管はもう閉じた")
}

impl Writer {
    fn new(end: StdChildStdin) -> io::Result<Writer> {
        let h = end.as_raw_handle();
        let mut q = libc::n_events { handle: -1 };
        cvt(unsafe { libc::n_events_create(&mut q) })?;
        // SAFETY: n_events_create が開いたハンドルで、ほかに持ち主は無い。
        let probe = unsafe { OwnedHandle::from_raw_handle(q.handle) };
        cvt(unsafe { libc::n_events_watch(q, libc::n_handle { handle: h }, libc::n_event::SENDABLE, 0) })?;
        let io = register(h, Interest::WRITABLE)?;
        Ok(Writer {
            open: Some(Writing { io, probe, end }),
        })
    }

    pub(super) fn into_stdio(mut self) -> io::Result<Stdio> {
        let Writing { io, probe, end } = self.open.take().ok_or_else(closed)?;
        io.into_inner()?;
        drop(probe);
        Ok(end.into())
    }
}

impl Writing {
    /// 送っても待たない時だけ送る。相手が閉じた後も送れる（送りが誤りを返す）。
    fn send(&self, buf: &[u8]) -> io::Result<usize> {
        let mut ready = libc::n_notification { token: 0, events: libc::n_event(0), reserved: 0, time: 0 };
        let probe = libc::n_events { handle: self.probe.as_raw_handle() };
        // 過ぎた期限 0 の待ちは、準備が無ければ timeout。
        let n = unsafe { libc::n_events_wait(probe, &mut ready, 1, 0) };
        if n == -(libc::N_ERR_TIMEOUT as libc::n_result) || n == 0 {
            return would_block();
        }
        cvt(n)?;
        let piece = &buf[..buf.len().min(SEND_MAX)];
        let r = unsafe {
            libc::n_channel_send(channel(self.end.as_raw_handle()), piece.as_ptr(), piece.len(), libc::n_handle { handle: -1 })
        };
        cvt(r).map(|_| piece.len())
    }
}

impl AsyncWrite for Writer {
    fn poll_write(self: Pin<&mut Self>, cx: &mut Context<'_>, buf: &[u8]) -> Poll<io::Result<usize>> {
        let Some(w) = self.open.as_ref() else {
            return Poll::Ready(Err(closed()));
        };
        if buf.is_empty() {
            return Poll::Ready(Ok(0));
        }
        w.io.registration().poll_write_io(cx, || w.io.try_io(|_| w.send(buf)))
    }

    /// 送りは呼出しの中で受け手の列に入る：溜めはこちらに無い。
    fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    /// 管を閉じる：channel に片側の終わりは無いので、書く側の端を閉じる。
    fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().open = None;
        Poll::Ready(Ok(()))
    }
}

impl fmt::Debug for Writer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Writer").field("end", &self.open.as_ref().map(|w| &w.end)).finish()
    }
}
