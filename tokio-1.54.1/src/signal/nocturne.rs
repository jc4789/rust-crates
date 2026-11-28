//! Ctrl+C（Nocturne）。
//!
//! Nocturne にシグナルは無い。端末の Ctrl+C は、アプリの割込みチャンネル（`n_interrupts`、
//! `struct n_launch` の `interrupts`）へのメッセージとして来る（docs/nocturne-native-abi.md §4）。シェルは
//! Ctrl+C を、引き受けている（`n_interrupts_claim()`）アプリにだけメッセージで送り、ほかは止める。
//!
//! 最初の `ctrl_c()` で、チャンネルを待つスレッドを起こしてから引き受けを言い、その後は返さない：
//! ほかの OS で、一度入れた Ctrl+C の扱いがプロセスの終わりまで続くのと同じ。端末に起動されていない
//! アプリにはチャンネルが無く、Ctrl+C は来ない。

use crate::signal::RxFuture;
use crate::sync::watch;

use std::io;
use std::sync::Mutex;

/// 知らせを配る者。最初の `ctrl_c()` で置き、プロセスの終わりまで持つ。
static SENDER: Mutex<Option<watch::Sender<()>>> = Mutex::new(None);

pub(super) fn ctrl_c() -> io::Result<RxFuture> {
    let mut sender = SENDER.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(tx) = sender.as_ref() {
        return Ok(RxFuture::new(tx.subscribe()));
    }
    let (tx, rx) = watch::channel(());
    let mut channel = libc::n_channel { handle: -1 };
    if unsafe { libc::n_interrupts(&mut channel) } >= 0 {
        let told = tx.clone();
        std::thread::Builder::new()
            .name("tokio-ctrl-c".into())
            .spawn(move || listen(channel, told))?;
        unsafe { libc::n_interrupts_claim() };
    }
    *sender = Some(tx);
    Ok(RxFuture::new(rx))
}

/// 割込みチャンネルのメッセージ一つが Ctrl+C 一つ。チャンネルが閉じたら、もう来ない。
fn listen(channel: libc::n_channel, told: watch::Sender<()>) {
    let mut message = [0u8; 64];
    loop {
        let mut attached = libc::n_handle { handle: -1 };
        let r = unsafe {
            libc::n_channel_receive(
                channel,
                message.as_mut_ptr(),
                message.len(),
                &mut attached,
                libc::n_channel_receive_options::DISCARD,
            )
        };
        if r == -(libc::N_ERR_NOT_READY as libc::n_result) {
            if unsafe { libc::n_channel_wait(channel, libc::N_CLOCK_NEVER) } < 0 {
                return;
            }
            continue;
        }
        if r < 0 {
            return;
        }
        told.send_replace(());
    }
}
