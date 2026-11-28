// SPDX-FileCopyrightText: Nocturne contributors
//
// SPDX-License-Identifier: Apache-2.0

// 生成器 host/contract が契約 nocturne.core 1.0 から作った。手で書き換えない。
// 生の層：C の名前のままの型と宣言。上の層（crate の根）と、ports/rust/build.py libc が使う。

#![allow(non_camel_case_types, non_upper_case_globals, non_snake_case, dead_code, unused_imports)]

// libc は std の依存として no_core で組むので、derive と assert! を core の prelude から引く（ports/rust/build.py libc が足す）。
use core::prelude::v1::*;

pub type n_result = i64;
/// 種類を問わないハンドル。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_handle {
    pub handle: i32,
}
pub const N_CONTRACT_MAJOR: u32 = 1;
pub const N_CONTRACT_MINOR: u32 = 0;

// ---- core ----

/// 終わりの無い締め切り（単調時計の ns の最大）。
pub const N_CLOCK_NEVER: u64 = (-1i64) as u64;
/// 名前（パスの一つの区切り）の byte の数の上限。
pub const N_NAME_MAX: u32 = 255;
/// 求めたもの（項、名前、チャネル）が無い。
pub const N_ERR_NOT_FOUND: u32 = 1;
/// 名前がもう使われている。
pub const N_ERR_EXISTS: u32 = 2;
/// 呼ぶ側に許されていない。
pub const N_ERR_DENIED: u32 = 3;
/// 記憶が足りない。
pub const N_ERR_NO_MEMORY: u32 = 4;
/// 形の規則に合わない求め（受ける側の検査が返す）。
pub const N_ERR_INVALID: u32 = 5;
/// ハンドルの種類がこの操作をしない。
pub const N_ERR_WRONG_KIND: u32 = 6;
/// ハンドルがこのアプリで開いていない。
pub const N_ERR_NO_HANDLE: u32 = 7;
/// 使われている。
pub const N_ERR_BUSY: u32 = 8;
/// まだ取るものが無い。そのイベントを待ってから呼び直す。
pub const N_ERR_NOT_READY: u32 = 9;
/// 相手の端が閉じた。
pub const N_ERR_CLOSED: u32 = 10;
/// 締め切りに着いた。
pub const N_ERR_TIMEOUT: u32 = 11;
/// 取り消された。
pub const N_ERR_CANCELLED: u32 = 12;
/// 渡した場所か範囲に収まらない。
pub const N_ERR_TOO_LARGE: u32 = 13;
/// フォルダーが空でない。
pub const N_ERR_NOT_EMPTY: u32 = 14;
/// 装置が失敗した。
pub const N_ERR_IO: u32 = 15;
/// 知らない値か欄（受ける側の検査が返す）、または持たない機能。
pub const N_ERR_UNSUPPORTED: u32 = 16;
/// 渡した記憶が使えない。
pub const N_ERR_BAD_ADDRESS: u32 = 17;
/// 呼んだアプリが止められている。
pub const N_ERR_STOPPED: u32 = 18;
/// フォルダーでない。
pub const N_ERR_NOT_FOLDER: u32 = 19;
/// フォルダーである。
pub const N_ERR_IS_FOLDER: u32 = 20;
/// 読むだけの場所。
pub const N_ERR_READ_ONLY: u32 = 21;
/// 媒体に空きが無い。
pub const N_ERR_NO_SPACE: u32 = 22;
/// 文書が Nocturne のプログラムでない。
pub const N_ERR_NOT_PROGRAM: u32 = 23;
/// 名前が長すぎる。
pub const N_ERR_NAME_TOO_LONG: u32 = 24;
/// そのアプリが無い（呼ぶ側の子でない）。
pub const N_ERR_NO_APP: u32 = 25;
/// 引数が多すぎる。
pub const N_ERR_TOO_MANY_ARGUMENTS: u32 = 26;
/// 相手が接続を切った。
pub const N_ERR_CONNECTION_RESET: u32 = 27;
/// 相手が接続を断った。
pub const N_ERR_CONNECTION_REFUSED: u32 = 28;
/// 住所がもう使われている。
pub const N_ERR_ADDRESS_IN_USE: u32 = 29;
/// 網が使えない。
pub const N_ERR_NETWORK_DOWN: u32 = 30;
/// 接続していない。
pub const N_ERR_NOT_CONNECTED: u32 = 31;
/// 相手に届かない。
pub const N_ERR_UNREACHABLE: u32 = 32;
/// 相手が約束に合わないことを言った。
pub const N_ERR_PROTOCOL: u32 = 33;
/// 別の版の系のために組まれている。
pub const N_ERR_WRONG_GENERATION: u32 = 34;
/// 装置か画面が電源の休止か静止の中にある。
pub const N_ERR_SUSPENDED: u32 = 35;
/// イメージの init が互いの終わりを待つ（読み込みの待ちの輪）。
pub const N_ERR_INIT_CYCLE: u32 = 36;
/// 中身がハッシュか形の約束と合わない。
pub const N_ERR_CORRUPT: u32 = 37;
/// 次の起動で効く。
pub const N_ERR_RESTART: u32 = 38;
/// ハンドルがイベントキューに知らせる出来事（n_events_watch の interest、通知の events）。ハンドルの種類ごとの
/// イベントの値は、この旗の値と同じ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_event(pub u32);
impl n_event {
    /// メッセージ、入力、接続、データが待っている。
    pub const RECEIVABLE: n_event = n_event(1 << 0);
    /// 送れる。
    pub const SENDABLE: n_event = n_event(1 << 1);
    /// 相手の端が閉じた。
    pub const CLOSED: n_event = n_event(1 << 2);
    /// アプリが終わった。
    pub const APP_ENDED: n_event = n_event(1 << 3);
    /// タイマーが来た。
    pub const TIMER: n_event = n_event(1 << 4);
    /// 見張っている記憶の語に知らせがあった。
    pub const ADDRESS: n_event = n_event(1 << 5);
    /// n_document_commit で始めた保存の結果が出た。
    pub const SAVED: n_event = n_event(1 << 6);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_event = n_event(127);
    pub const fn contains(self, other: n_event) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_event {
    type Output = n_event;
    fn bitor(self, o: n_event) -> n_event {
        n_event(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_event {
    type Output = n_event;
    fn bitand(self, o: n_event) -> n_event {
        n_event(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_event {
    fn bitor_assign(&mut self, o: n_event) {
        self.0 |= o.0;
    }
}
pub const N_EVENT_RECEIVABLE: n_event = n_event::RECEIVABLE;
pub const N_EVENT_SENDABLE: n_event = n_event::SENDABLE;
pub const N_EVENT_CLOSED: n_event = n_event::CLOSED;
pub const N_EVENT_APP_ENDED: n_event = n_event::APP_ENDED;
pub const N_EVENT_TIMER: n_event = n_event::TIMER;
pub const N_EVENT_ADDRESS: n_event = n_event::ADDRESS;
pub const N_EVENT_SAVED: n_event = n_event::SAVED;
/// 開いた文書。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_document {
    pub handle: i32,
}
pub const N_DOCUMENT_SAVED: u32 = 64;
/// メッセージのチャネルの端。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_channel {
    pub handle: i32,
}
pub const N_CHANNEL_RECEIVABLE: u32 = 1;
pub const N_CHANNEL_SENDABLE: u32 = 2;
pub const N_CHANNEL_CLOSED: u32 = 4;
/// 共有のページ。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_shared {
    pub handle: i32,
}
/// アプリ（起動したもの、開いたもの）。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_app {
    pub handle: i32,
}
pub const N_APP_ENDED: u32 = 8;
/// イベントキュー。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_events {
    pub handle: i32,
}
pub const N_EVENTS_RECEIVABLE: u32 = 1;
/// 見張り：見張っているものが変わると受け取れる。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_watch {
    pub handle: i32,
}
pub const N_WATCH_RECEIVABLE: u32 = 1;
pub const N_WATCH_CLOSED: u32 = 4;
/// コードの領域。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_code {
    pub handle: i32,
}
/// 結び付けの表。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_binding {
    pub handle: i32,
}
/// 特権を一つ持つ能力。持つことが権限の証明で、起動の引き渡しで子へ渡す。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_capability {
    pub handle: i32,
}
/// ハンドルの種類（n_handle_kind）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_kind(pub u32);
impl n_kind {
    pub const DOCUMENT: n_kind = n_kind(1);
    pub const FOLDER: n_kind = n_kind(2);
    pub const CHANNEL: n_kind = n_kind(3);
    pub const SHARED: n_kind = n_kind(5);
    pub const APP: n_kind = n_kind(6);
    pub const EVENTS: n_kind = n_kind(7);
    pub const DEVICE: n_kind = n_kind(8);
    pub const TCP: n_kind = n_kind(9);
    pub const WATCH: n_kind = n_kind(13);
    pub const CAPABILITY: n_kind = n_kind(14);
    pub const CONSOLE: n_kind = n_kind(15);
    pub const UDP: n_kind = n_kind(16);
    pub const ECHO: n_kind = n_kind(17);
    pub const GPU_FENCE: n_kind = n_kind(25);
    pub const GPU_POINT: n_kind = n_kind(26);
    pub const GPU_BUFFER: n_kind = n_kind(27);
    pub const CODE: n_kind = n_kind(29);
    pub const BINDING: n_kind = n_kind(33);
}
pub const N_KIND_DOCUMENT: n_kind = n_kind::DOCUMENT;
pub const N_KIND_FOLDER: n_kind = n_kind::FOLDER;
pub const N_KIND_CHANNEL: n_kind = n_kind::CHANNEL;
pub const N_KIND_SHARED: n_kind = n_kind::SHARED;
pub const N_KIND_APP: n_kind = n_kind::APP;
pub const N_KIND_EVENTS: n_kind = n_kind::EVENTS;
pub const N_KIND_DEVICE: n_kind = n_kind::DEVICE;
pub const N_KIND_TCP: n_kind = n_kind::TCP;
pub const N_KIND_WATCH: n_kind = n_kind::WATCH;
pub const N_KIND_CAPABILITY: n_kind = n_kind::CAPABILITY;
pub const N_KIND_CONSOLE: n_kind = n_kind::CONSOLE;
pub const N_KIND_UDP: n_kind = n_kind::UDP;
pub const N_KIND_ECHO: n_kind = n_kind::ECHO;
pub const N_KIND_GPU_FENCE: n_kind = n_kind::GPU_FENCE;
pub const N_KIND_GPU_POINT: n_kind = n_kind::GPU_POINT;
pub const N_KIND_GPU_BUFFER: n_kind = n_kind::GPU_BUFFER;
pub const N_KIND_CODE: n_kind = n_kind::CODE;
pub const N_KIND_BINDING: n_kind = n_kind::BINDING;
/// 記憶の番地の範囲。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_range {
    pub address: usize,
    pub bytes: usize,
}
impl Default for n_range {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_range>() == 16);
const _: () = assert!(core::mem::offset_of!(n_range, address) == 0);
const _: () = assert!(core::mem::offset_of!(n_range, bytes) == 8);
/// イベントキューの通知：見張りの token と、起きた出来事と、その時刻（単調時計の ns）。時刻はタイマーなら格子の上の
/// 予定の時刻、ほかはカーネルが変化を知った時刻で、待ちの遅れと周期のずれを時計を読み直さずに測れる。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_notification {
    pub token: u64,
    pub events: n_event,
    pub reserved: u32,
    pub time: u64,
}
impl Default for n_notification {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_notification>() == 24);
const _: () = assert!(core::mem::offset_of!(n_notification, token) == 0);
const _: () = assert!(core::mem::offset_of!(n_notification, events) == 8);
const _: () = assert!(core::mem::offset_of!(n_notification, reserved) == 12);
const _: () = assert!(core::mem::offset_of!(n_notification, time) == 16);
unsafe extern "C" {
    /// 結果コードの文（言語の設定によらない）を text に写し、全部の byte の数を返す。code は負でも正でもよい。
    pub fn n_result_text(code: i64, text: *mut u8, text_capacity: usize) -> n_result;
    /// ハンドルを閉じる。置き換えの形で開いた文書は、閉じると保存する。
    pub fn n_handle_close(handle: n_handle) -> n_result;
    /// ハンドルの種類。
    pub fn n_handle_kind(handle: n_handle) -> n_result;
    /// 同じハンドルの二つ目の番号。錠、見張りの数、文書の版などハンドルの状態は共有し、最後の番号が閉じるまで生きる。
    pub fn n_handle_duplicate(handle: n_handle, result: *mut n_handle) -> n_result;
}

// ---- account ----

/// 合言葉の byte の数の上限。
pub const N_ACCOUNT_PASSWORD_MAX: u32 = 255;
/// 利用者の級。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_account_class(pub u32);
impl n_account_class {
    pub const USER: n_account_class = n_account_class(0);
    pub const ADMIN: n_account_class = n_account_class(1);
}
pub const N_ACCOUNT_CLASS_USER: n_account_class = n_account_class::USER;
pub const N_ACCOUNT_CLASS_ADMIN: n_account_class = n_account_class::ADMIN;
/// 要求の種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_accounts_op(pub u32);
impl n_accounts_op {
    /// 全部の利用者（accounts_list を使う）。
    pub const LIST: n_accounts_op = n_accounts_op(1);
    /// 相手自身。システムの身元は not_found。
    pub const SELF: n_accounts_op = n_accounts_op(2);
    /// 利用者を作る。一人目は誰が頼んでも admin になり、二人目からは管理者の級以上。
    pub const CREATE: n_accounts_op = n_accounts_op(3);
    /// name と password が合えば、その利用者（システムの級）。
    pub const VERIFY: n_accounts_op = n_accounts_op(4);
    /// user の級を account_class にする（管理者の級以上。最後の admin は下げられない）。
    pub const SET_CLASS: n_accounts_op = n_accounts_op(5);
    /// user のフォルダーと一時フォルダーを用意する（システムの級）。
    pub const PREPARE: n_accounts_op = n_accounts_op(6);
}
pub const N_ACCOUNTS_OP_LIST: n_accounts_op = n_accounts_op::LIST;
pub const N_ACCOUNTS_OP_SELF: n_accounts_op = n_accounts_op::SELF;
pub const N_ACCOUNTS_OP_CREATE: n_accounts_op = n_accounts_op::CREATE;
pub const N_ACCOUNTS_OP_VERIFY: n_accounts_op = n_accounts_op::VERIFY;
pub const N_ACCOUNTS_OP_SET_CLASS: n_accounts_op = n_accounts_op::SET_CLASS;
pub const N_ACCOUNTS_OP_PREPARE: n_accounts_op = n_accounts_op::PREPARE;
/// 一人の利用者。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_account {
    /// 1 から。
    pub user: u32,
    pub account_class: n_account_class,
    /// 起動の時に合言葉なしで入る。
    pub auto_login: u32,
    pub has_password: u32,
    pub name: [u8; 64],
    /// "C:\Users\" と名前。
    pub folder: [u8; 96],
}
impl Default for n_account {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_account>() == 176);
const _: () = assert!(core::mem::offset_of!(n_account, user) == 0);
const _: () = assert!(core::mem::offset_of!(n_account, account_class) == 4);
const _: () = assert!(core::mem::offset_of!(n_account, auto_login) == 8);
const _: () = assert!(core::mem::offset_of!(n_account, has_password) == 12);
const _: () = assert!(core::mem::offset_of!(n_account, name) == 16);
const _: () = assert!(core::mem::offset_of!(n_account, folder) == 80);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_accounts_request {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub op: n_accounts_op,
    pub user: u32,
    pub account_class: n_account_class,
    pub auto_login: u32,
    pub name: [u8; 64],
    pub password: [u8; 256],
}
impl Default for n_accounts_request {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_ACCOUNTS_REQUEST_FIRST_BYTES: u32 = 344;
const _: () = assert!(core::mem::size_of::<n_accounts_request>() == 344);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, op) == 8);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, user) == 12);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, account_class) == 16);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, auto_login) == 20);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, name) == 24);
const _: () = assert!(core::mem::offset_of!(n_accounts_request, password) == 88);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_accounts_reply {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub count: u32,
    pub reserved_tail: u32,
    pub account: n_account,
}
impl Default for n_accounts_reply {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_ACCOUNTS_REPLY_FIRST_BYTES: u32 = 192;
const _: () = assert!(core::mem::size_of::<n_accounts_reply>() == 192);
const _: () = assert!(core::mem::offset_of!(n_accounts_reply, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_accounts_reply, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_accounts_reply, count) == 8);
const _: () = assert!(core::mem::offset_of!(n_accounts_reply, reserved_tail) == 12);
const _: () = assert!(core::mem::offset_of!(n_accounts_reply, account) == 16);
unsafe extern "C" {
    /// 一つの要求と一つの応答。全部の利用者は accounts_list で読む。
    pub fn n_accounts_call(request: *const n_accounts_request, reply: *mut n_accounts_reply) -> n_result;
    /// 全部の利用者を accounts に容量まで書き、全部の数を返す。
    pub fn n_accounts_list(accounts: *mut n_account, accounts_capacity: usize) -> n_result;
}

// ---- app ----

/// 流れの組：入力、出力、記録。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_stream(pub u32);
impl n_stream {
    pub const INPUT: n_stream = n_stream(1 << 0);
    pub const OUTPUT: n_stream = n_stream(1 << 1);
    pub const LOG: n_stream = n_stream(1 << 2);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_stream = n_stream(7);
    pub const fn contains(self, other: n_stream) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_stream {
    type Output = n_stream;
    fn bitor(self, o: n_stream) -> n_stream {
        n_stream(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_stream {
    type Output = n_stream;
    fn bitand(self, o: n_stream) -> n_stream {
        n_stream(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_stream {
    fn bitor_assign(&mut self, o: n_stream) {
        self.0 |= o.0;
    }
}
pub const N_STREAM_INPUT: n_stream = n_stream::INPUT;
pub const N_STREAM_OUTPUT: n_stream = n_stream::OUTPUT;
pub const N_STREAM_LOG: n_stream = n_stream::LOG;
/// 起動の選び。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_launch_options(pub u32);
impl n_launch_options {
    /// 子は親のプログラムの番号を継ぐ（同じアプリの別のプロセス）。
    pub const SAME_PROGRAM: n_launch_options = n_launch_options(1 << 0);
    /// 登録されていないプログラムを launch の table で起動する。
    pub const TABLE: n_launch_options = n_launch_options(1 << 1);
    /// 子の身元を launch の identity にする。
    pub const IDENTITY: n_launch_options = n_launch_options(1 << 2);
    /// 起動元が実行できる記憶を新しく作る権利を持てば、それも handles の後ろに足して子へ渡す（組んだプログラムを走らせる
    /// 道具：cargo run、ビルドスクリプト、コンパイラーの子。run_wait はいつも渡す）。持たなければ何も足さない。
    pub const EXECUTE: n_launch_options = n_launch_options(1 << 3);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_launch_options = n_launch_options(15);
    pub const fn contains(self, other: n_launch_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_launch_options {
    type Output = n_launch_options;
    fn bitor(self, o: n_launch_options) -> n_launch_options {
        n_launch_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_launch_options {
    type Output = n_launch_options;
    fn bitand(self, o: n_launch_options) -> n_launch_options {
        n_launch_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_launch_options {
    fn bitor_assign(&mut self, o: n_launch_options) {
        self.0 |= o.0;
    }
}
pub const N_LAUNCH_OPTIONS_SAME_PROGRAM: n_launch_options = n_launch_options::SAME_PROGRAM;
pub const N_LAUNCH_OPTIONS_TABLE: n_launch_options = n_launch_options::TABLE;
pub const N_LAUNCH_OPTIONS_IDENTITY: n_launch_options = n_launch_options::IDENTITY;
pub const N_LAUNCH_OPTIONS_EXECUTE: n_launch_options = n_launch_options::EXECUTE;
/// 子の身元：user と session を親と変えるには identity_grant に身元を与える能力を渡す。class は親を越えられない。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_launch_identity {
    pub user: u32,
    pub session: u32,
    pub class: n_class,
    pub reserved: u32,
}
impl Default for n_launch_identity {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_launch_identity>() == 16);
const _: () = assert!(core::mem::offset_of!(n_launch_identity, user) == 0);
const _: () = assert!(core::mem::offset_of!(n_launch_identity, session) == 4);
const _: () = assert!(core::mem::offset_of!(n_launch_identity, class) == 8);
const _: () = assert!(core::mem::offset_of!(n_launch_identity, reserved) == 12);
/// 起動が子へ渡せる文の byte の数の上限：プログラムのパス、今のフォルダー、引数と環境の項（どれも後ろの 0 の byte を
/// 含む）に、引数と環境の項ごとと二つの並びの終わりに 8 byte ずつを足した数。越えれば too_many_arguments。
pub const N_LAUNCH_MAX_BYTES: u64 = 4194304;
/// 起動の求め。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_launch {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 引数：各引数の後ろに 0 の byte を置いて並べた文。最初の引数はプログラムの名前。
    pub arguments: *const u8,
    pub arguments_bytes: u64,
    /// 環境："NAME=value" の後ろに 0 の byte を置いて並べた文。
    pub environment: *const u8,
    pub environment_bytes: u64,
    /// 子へ渡すハンドル（能力と受け口）。負の項は空きとして渡す。
    pub handles: *const n_handle,
    pub handles_count: u64,
    /// 子の今のフォルダー。空なら起動元の今のフォルダー。
    pub folder: *const u8,
    pub folder_bytes: u64,
    /// 子の入力、出力、記録の流れ。負なら渡さない。
    pub input: n_handle,
    pub output: n_handle,
    pub log: n_handle,
    /// Ctrl+C の知らせを受けるチャネル。負なら無し。
    pub interrupts: n_handle,
    /// 身元を与える能力（options の identity で user か session を変える時）。負なら無し。
    pub identity_grant: n_handle,
    /// 結び付けの表（options の table の時）。
    pub table: n_handle,
    /// 渡す流れのうち端末へつながるもの（launch_terminal）。
    pub terminal: n_stream,
    pub options: n_launch_options,
    pub identity: n_launch_identity,
    /// 子に分ける固定できる量（image_prepare が固定できる記憶。byte、頁に切り下げる）。起動元の残りから引き、子と、子が
    /// 分けた先が全部終われば起動元へ戻る。0 なら子は固定できない。
    pub pinnable: u64,
}
impl Default for n_launch {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_LAUNCH_FIRST_BYTES: u32 = 128;
const _: () = assert!(core::mem::size_of::<n_launch>() == 128);
const _: () = assert!(core::mem::offset_of!(n_launch, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_launch, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_launch, arguments) == 8);
const _: () = assert!(core::mem::offset_of!(n_launch, environment) == 24);
const _: () = assert!(core::mem::offset_of!(n_launch, handles) == 40);
const _: () = assert!(core::mem::offset_of!(n_launch, folder) == 56);
const _: () = assert!(core::mem::offset_of!(n_launch, input) == 72);
const _: () = assert!(core::mem::offset_of!(n_launch, output) == 76);
const _: () = assert!(core::mem::offset_of!(n_launch, log) == 80);
const _: () = assert!(core::mem::offset_of!(n_launch, interrupts) == 84);
const _: () = assert!(core::mem::offset_of!(n_launch, identity_grant) == 88);
const _: () = assert!(core::mem::offset_of!(n_launch, table) == 92);
const _: () = assert!(core::mem::offset_of!(n_launch, terminal) == 96);
const _: () = assert!(core::mem::offset_of!(n_launch, options) == 100);
const _: () = assert!(core::mem::offset_of!(n_launch, identity) == 104);
const _: () = assert!(core::mem::offset_of!(n_launch, pinnable) == 120);
/// アプリの終わり方の種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_app_end_kind(pub u32);
impl n_app_end_kind {
    /// プログラムが自分で終わった。
    pub const EXITED: n_app_end_kind = n_app_end_kind(1);
    /// プログラムが先へ進めず、自分を失敗として打ち切った（app_abort）。
    pub const ABORTED: n_app_end_kind = n_app_end_kind(2);
    /// スレッドの一つで、カーネルが解かない CPU の例外が起きた。
    pub const FAULT: n_app_end_kind = n_app_end_kind(3);
    /// スレッドの一つが資源の上限を越えた。
    pub const RESOURCE: n_app_end_kind = n_app_end_kind(4);
    /// エントリーイメージの外の命令でカーネルへ入った。
    pub const FOREIGN_CALL: n_app_end_kind = n_app_end_kind(5);
    /// 止められた。
    pub const STOPPED: n_app_end_kind = n_app_end_kind(6);
}
pub const N_APP_END_KIND_EXITED: n_app_end_kind = n_app_end_kind::EXITED;
pub const N_APP_END_KIND_ABORTED: n_app_end_kind = n_app_end_kind::ABORTED;
pub const N_APP_END_KIND_FAULT: n_app_end_kind = n_app_end_kind::FAULT;
pub const N_APP_END_KIND_RESOURCE: n_app_end_kind = n_app_end_kind::RESOURCE;
pub const N_APP_END_KIND_FOREIGN_CALL: n_app_end_kind = n_app_end_kind::FOREIGN_CALL;
pub const N_APP_END_KIND_STOPPED: n_app_end_kind = n_app_end_kind::STOPPED;
/// 終わりが起きた所。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_place {
    /// スレッドの番号。
    pub thread: u64,
    /// 命令の番地。
    pub address: u64,
    /// その時に走っていた CPU の番号。
    pub cpu: u32,
    pub reserved: u32,
}
impl Default for n_app_place {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_place>() == 24);
const _: () = assert!(core::mem::offset_of!(n_app_place, thread) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_place, address) == 8);
const _: () = assert!(core::mem::offset_of!(n_app_place, cpu) == 16);
const _: () = assert!(core::mem::offset_of!(n_app_place, reserved) == 20);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_exited {
    /// プログラムが渡した code。0 が成功。
    pub code: i32,
    pub reserved: u32,
}
impl Default for n_app_exited {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_exited>() == 8);
const _: () = assert!(core::mem::offset_of!(n_app_exited, code) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_exited, reserved) == 4);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_aborted {
    /// 打ち切ったスレッド。
    pub thread: u64,
    /// 打ち切りを呼んだ番地。プログラムが申告した値で、カーネルは確かめない。
    pub from: u64,
}
impl Default for n_app_aborted {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_aborted>() == 16);
const _: () = assert!(core::mem::offset_of!(n_app_aborted, thread) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_aborted, from) == 8);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_fault {
    pub at: n_app_place,
    /// 頁違反（vector 14）で触れた番地。ほかは 0。
    pub address: u64,
    /// 例外の誤りの code。持たない例外は 0。
    pub error: u64,
    /// 例外の番号（AMD64 APM Vol.2 の Table 8-1）。
    pub vector: u32,
    pub reserved: u32,
}
impl Default for n_app_fault {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_fault>() == 48);
const _: () = assert!(core::mem::offset_of!(n_app_fault, at) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_fault, address) == 24);
const _: () = assert!(core::mem::offset_of!(n_app_fault, error) == 32);
const _: () = assert!(core::mem::offset_of!(n_app_fault, vector) == 40);
const _: () = assert!(core::mem::offset_of!(n_app_fault, reserved) == 44);
/// 越えた資源。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_app_resource(pub u32);
impl n_app_resource {
    /// スレッドの stack を使い切った。
    pub const STACK: n_app_resource = n_app_resource(1);
    /// 頁の記憶が無かった。
    pub const MEMORY: n_app_resource = n_app_resource(2);
}
pub const N_APP_RESOURCE_STACK: n_app_resource = n_app_resource::STACK;
pub const N_APP_RESOURCE_MEMORY: n_app_resource = n_app_resource::MEMORY;
/// memory の資源の、番地の空間の区間。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_app_region(pub u32);
impl n_app_region {
    pub const UNKNOWN: n_app_region = n_app_region(0);
    /// プログラムのイメージ。
    pub const IMAGE: n_app_region = n_app_region(1);
    pub const STACK: n_app_region = n_app_region(2);
    /// 共有のマップ。
    pub const SHARED: n_app_region = n_app_region(3);
    /// 予約の区間の私的な頁。
    pub const RESERVATION: n_app_region = n_app_region(4);
}
pub const N_APP_REGION_UNKNOWN: n_app_region = n_app_region::UNKNOWN;
pub const N_APP_REGION_IMAGE: n_app_region = n_app_region::IMAGE;
pub const N_APP_REGION_STACK: n_app_region = n_app_region::STACK;
pub const N_APP_REGION_SHARED: n_app_region = n_app_region::SHARED;
pub const N_APP_REGION_RESERVATION: n_app_region = n_app_region::RESERVATION;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_resource_end {
    pub at: n_app_place,
    /// 触れた番地。
    pub address: u64,
    pub resource: n_app_resource,
    pub region: n_app_region,
}
impl Default for n_app_resource_end {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_resource_end>() == 40);
const _: () = assert!(core::mem::offset_of!(n_app_resource_end, at) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_resource_end, address) == 24);
const _: () = assert!(core::mem::offset_of!(n_app_resource_end, resource) == 32);
const _: () = assert!(core::mem::offset_of!(n_app_resource_end, region) == 36);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_foreign_call {
    /// address はカーネルへ入った命令の次の番地。
    pub at: n_app_place,
    /// 呼び出しの番号。
    pub call: u64,
}
impl Default for n_app_foreign_call {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_foreign_call>() == 32);
const _: () = assert!(core::mem::offset_of!(n_app_foreign_call, at) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_foreign_call, call) == 24);
/// 止めたわけ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_app_stop_reason(pub u32);
impl n_app_stop_reason {
    /// アプリが app_stop で止めた。
    pub const ASKED: n_app_stop_reason = n_app_stop_reason(1);
    /// セッションの管理者がセッションを終えた。
    pub const SESSION: n_app_stop_reason = n_app_stop_reason(2);
    /// システムが電源断か再起動の前に止めた。
    pub const POWER: n_app_stop_reason = n_app_stop_reason(3);
}
pub const N_APP_STOP_REASON_ASKED: n_app_stop_reason = n_app_stop_reason::ASKED;
pub const N_APP_STOP_REASON_SESSION: n_app_stop_reason = n_app_stop_reason::SESSION;
pub const N_APP_STOP_REASON_POWER: n_app_stop_reason = n_app_stop_reason::POWER;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_stopped {
    pub reason: n_app_stop_reason,
    pub reserved: u32,
    /// 止めたアプリの識別子。システムなら 0。
    pub by_app: u64,
    /// 止めたアプリの身元。システムなら 0 の欄。
    pub by: n_identity,
    /// asked で、止めるよう頼まれたアプリ（このアプリか、tree で頼まれたその上のアプリ）。ほかは 0。
    pub asked_app: u64,
    /// 止めたアプリのプログラムの名前。
    pub by_program: [u8; 32],
}
impl Default for n_app_stopped {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_app_stopped>() == 80);
const _: () = assert!(core::mem::offset_of!(n_app_stopped, reason) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_stopped, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_app_stopped, by_app) == 8);
const _: () = assert!(core::mem::offset_of!(n_app_stopped, by) == 16);
const _: () = assert!(core::mem::offset_of!(n_app_stopped, asked_app) == 40);
const _: () = assert!(core::mem::offset_of!(n_app_stopped, by_program) == 48);
#[repr(C)]
#[derive(Copy, Clone)]
pub union n_app_end_how {
    pub how: [u8; 128],
    pub exited: n_app_exited,
    pub aborted: n_app_aborted,
    pub fault: n_app_fault,
    pub resource: n_app_resource_end,
    pub foreign_call: n_app_foreign_call,
    pub stopped: n_app_stopped,
}
/// アプリの終わり方。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_end {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub kind: n_app_end_kind,
    pub reserved_1: u32,
    pub how: n_app_end_how,
}
impl Default for n_app_end {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_APP_END_FIRST_BYTES: u32 = 144;
const _: () = assert!(core::mem::size_of::<n_app_end>() == 144);
const _: () = assert!(core::mem::offset_of!(n_app_end, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_end, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_app_end, kind) == 8);
const _: () = assert!(core::mem::offset_of!(n_app_end, reserved_1) == 12);
const _: () = assert!(core::mem::offset_of!(n_app_end, how) == 16);
/// app_stop の選び。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_app_stop_options(pub u32);
impl n_app_stop_options {
    /// そのアプリが起動したアプリも全部止める。
    pub const TREE: n_app_stop_options = n_app_stop_options(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_app_stop_options = n_app_stop_options(1);
    pub const fn contains(self, other: n_app_stop_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_app_stop_options {
    type Output = n_app_stop_options;
    fn bitor(self, o: n_app_stop_options) -> n_app_stop_options {
        n_app_stop_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_app_stop_options {
    type Output = n_app_stop_options;
    fn bitand(self, o: n_app_stop_options) -> n_app_stop_options {
        n_app_stop_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_app_stop_options {
    fn bitor_assign(&mut self, o: n_app_stop_options) {
        self.0 |= o.0;
    }
}
pub const N_APP_STOP_OPTIONS_TREE: n_app_stop_options = n_app_stop_options::TREE;
/// ハンドルのアプリの今。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_status {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 終わっていないスレッドの数。
    pub threads: u32,
    /// そのうち、眠り、待ち、止める呼び出しの中にある数。
    pub waiting: u32,
    /// 最初のスレッド（終わるとアプリが終わる）の今。
    pub main_state: n_thread_status,
    pub reserved_1: u32,
    /// 走らせているプログラムの名前（収まるだけ）。
    pub program: [u8; 32],
}
impl Default for n_app_status {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_APP_STATUS_FIRST_BYTES: u32 = 56;
const _: () = assert!(core::mem::size_of::<n_app_status>() == 56);
const _: () = assert!(core::mem::offset_of!(n_app_status, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_status, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_app_status, threads) == 8);
const _: () = assert!(core::mem::offset_of!(n_app_status, waiting) == 12);
const _: () = assert!(core::mem::offset_of!(n_app_status, main_state) == 16);
const _: () = assert!(core::mem::offset_of!(n_app_status, reserved_1) == 20);
const _: () = assert!(core::mem::offset_of!(n_app_status, program) == 24);
/// ハンドルのアプリの起動の段の時刻、ページフォールト、頁の数。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_app_usage {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 段 s の時刻（単調時計の ns）は stage_ns[s - 1]。達していない段は 0。
    pub stage_ns: [u64; 5],
    /// ページフォールトの種類 k の回数は fault_kinds[k - 1]（全部のスレッドの累積）。
    pub fault_kinds: [u64; 6],
    /// 作った私的なページ。
    pub faults_made: u64,
    /// マップした共有のページ。
    pub faults_mapped: u64,
    /// 待ったページフォールト：pager の答えか、文書の読み込み。
    pub faults_waited: u64,
    /// ページフォールトにかかった時間の合計（ns）。
    pub faults_ns: u64,
    /// 今の私的なページ（終わったアプリは 0）。
    pub private_pages: u64,
    /// 今マップしている共有のページ。
    pub shared_pages: u64,
    /// 最初の命令の前の私的なページ。
    pub first_private_pages: u64,
    /// 最初の命令の前の共有のページ。
    pub first_shared_pages: u64,
}
impl Default for n_app_usage {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_APP_USAGE_FIRST_BYTES: u32 = 160;
const _: () = assert!(core::mem::size_of::<n_app_usage>() == 160);
const _: () = assert!(core::mem::offset_of!(n_app_usage, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_app_usage, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_app_usage, stage_ns) == 8);
const _: () = assert!(core::mem::offset_of!(n_app_usage, fault_kinds) == 48);
const _: () = assert!(core::mem::offset_of!(n_app_usage, faults_made) == 96);
const _: () = assert!(core::mem::offset_of!(n_app_usage, faults_mapped) == 104);
const _: () = assert!(core::mem::offset_of!(n_app_usage, faults_waited) == 112);
const _: () = assert!(core::mem::offset_of!(n_app_usage, faults_ns) == 120);
const _: () = assert!(core::mem::offset_of!(n_app_usage, private_pages) == 128);
const _: () = assert!(core::mem::offset_of!(n_app_usage, shared_pages) == 136);
const _: () = assert!(core::mem::offset_of!(n_app_usage, first_private_pages) == 144);
const _: () = assert!(core::mem::offset_of!(n_app_usage, first_shared_pages) == 152);
unsafe extern "C" {
    /// path のプログラムを起動し、アプリのハンドル（終わると ended）を返す。終わった記録を刈り取る仕事は無い。launch が無ければ
    /// 引数も流れも渡さない。プログラムのイメージでないテキストの文書は、最初の行の "#!" が名指すプログラム（無ければ sh）が
    /// 走らせる。結び付けで起動できなければ、理由を image_failure で読む。
    pub fn n_app_launch(path: *const u8, path_bytes: usize, launch: *const n_launch, result: *mut n_app) -> n_result;
    /// 三つの流れのうち、このアプリの端末へつながる流れ（terminal）の組。子を自分の端末につなげる起動元が launch の terminal
    /// に入れる。
    pub fn n_launch_terminal(input: n_handle, output: n_handle, log: n_handle) -> n_stream;
    /// アプリが終わっていれば、その終わり方を end に書く。until まで待ち、過ぎれば timeout。呼んだ時に過ぎた until は待たずに
    /// 見る：まだなら not_ready。
    pub fn n_app_result(app: n_app, until: u64, end: *mut n_app_end) -> n_result;
    /// 終わり方の行の文（result_text と同じく言語の設定によらない）を text にコピーし、全部の byte の数を返す。
    pub fn n_app_end_text(end: *const n_app_end, text: *mut u8, text_capacity: usize) -> n_result;
    /// 終わり方がプログラムの成功か：exited で code 0。
    pub fn n_app_end_success(end: *const n_app_end) -> n_result;
    /// このアプリを失敗として打ち切る（aborted）。from は打ち切りを呼んだ番地で、待つ者に見せる。戻らない。
    pub fn n_app_abort(from: usize) -> !;
    /// アプリを止める。
    pub fn n_app_stop(app: n_app, options: n_app_stop_options) -> n_result;
    /// このアプリの識別子。
    pub fn n_app_self() -> u64;
    /// このアプリを起動したアプリの識別子。無いか終わったなら not_found。
    pub fn n_app_parent(result: *mut u64) -> n_result;
    /// 走っているアプリを、アプリの一覧が見せる識別子で開く。
    pub fn n_app_open(id: u64, result: *mut n_app) -> n_result;
    /// ハンドルのアプリの識別子（終わった後も。識別子は使い回さない）。
    pub fn n_app_id(app: n_app, result: *mut u64) -> n_result;
    /// 識別子 id のアプリが終わったと分かっているか：app_open が no_app を言う。届かない（denied）アプリと、見るのに失敗した
    /// 時は偽。
    pub fn n_app_has_ended(id: u64) -> u8;
    /// ハンドルのアプリの今。終わりが始まった後は no_app。
    pub fn n_app_info(app: n_app, status: *mut n_app_status) -> n_result;
    /// ハンドルのアプリの起動の段の時刻、ページフォールト、頁の数。終わったアプリも読め、今の頁は 0。
    pub fn n_app_stats(app: n_app, usage: *mut n_app_usage) -> n_result;
    /// このアプリが起動した走っているアプリの識別子を ids の容量まで書き、全部の数を返す（ハンドルは app_open で）。
    pub fn n_app_children(ids: *mut u64, ids_capacity: usize) -> n_result;
    /// このアプリのスレッド（thread_create の番号）の今。ほかは not_found。
    pub fn n_thread_state(thread: u32) -> n_result;
    /// このアプリのスレッドが使った CPU の時間（ns。終わったスレッドも）。
    pub fn n_app_cpu_ns() -> u64;
    /// このアプリの私的なページの今の byte。
    pub fn n_app_memory() -> u64;
    /// メッセージが系の記録に足されるチャネル。開いた者が admin 以上なら、channel_receive で記録の本文も受ける（最初の受け
    /// 取りの時にカーネルが持つ一番古い記録から）。
    pub fn n_system_log_open(result: *mut n_channel) -> n_result;
    /// 起動の引数の数。
    pub fn n_argument_count() -> usize;
    /// index 番目の引数を text にコピーし、全部の byte の数を返す。
    pub fn n_argument(index: usize, text: *mut u8, text_capacity: usize) -> n_result;
    /// 起動の環境の項（"NAME=value"）の数。
    pub fn n_environment_count() -> usize;
    /// index 番目の環境の項を text にコピーし、全部の byte の数を返す。
    pub fn n_environment(index: usize, text: *mut u8, text_capacity: usize) -> n_result;
    /// このアプリの入力の流れ。無ければ not_found。
    pub fn n_input(result: *mut n_handle) -> n_result;
    /// このアプリの出力の流れ。
    pub fn n_output(result: *mut n_handle) -> n_result;
    /// このアプリの記録の流れ。
    pub fn n_log(result: *mut n_handle) -> n_result;
    /// プログラム（find_program）をこのアプリの入力、出力、記録、フォルダー、端末で起動し、終わり方を end に書く。arguments は
    /// launch の arguments と同じ形。until を過ぎれば timeout で、アプリは走り続ける。呼ぶ側が実行できる記憶を新しく作る権利を
    /// 持てば、それも渡す。
    pub fn n_run_wait(path: *const u8, path_bytes: usize, arguments: *const u8, arguments_bytes: usize, until: u64, end: *mut n_app_end) -> n_result;
    /// プログラムの文書の完全なパスを path にコピーする。フォルダーを持たない名前（"clang"）は、マシンの世代と自分の利用者の世代の
    /// パッケージが宣言するコマンドの名前で、プログラムの台帳が答えるパス。ほかの名前は完全なパスにして、その文書か、無く
    /// 名前が .NOS で終わらなければ .NOS を足した文書。無ければ not_found。
    pub fn n_find_program(name: *const u8, name_bytes: usize, path: *mut u8, path_capacity: usize) -> n_result;
    /// 範囲 user（0 はマシン、ほかは利用者の番号）の今の世代の文書（part 0）か、その世代の文書のパッケージの並びの i 番目の
    /// 宣言の文書（part i + 1）を読むために開く。マシンは誰でも、利用者の範囲はその利用者と admin 以上が開ける。
    pub fn n_generation_open(user: u32, part: u32, result: *mut n_document) -> n_result;
    /// 世代が切り替わると受け取れる見張り。
    pub fn n_generation_watch(result: *mut n_watch) -> n_result;
}

// ---- audio ----

/// 標本の形。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_sample(pub u16);
impl n_audio_sample {
    /// int16_t。
    pub const S16: n_audio_sample = n_audio_sample(0);
    /// int32_t。
    pub const S32: n_audio_sample = n_audio_sample(1);
    /// float、-1 から 1。
    pub const F32: n_audio_sample = n_audio_sample(2);
}
pub const N_AUDIO_SAMPLE_S16: n_audio_sample = n_audio_sample::S16;
pub const N_AUDIO_SAMPLE_S32: n_audio_sample = n_audio_sample::S32;
pub const N_AUDIO_SAMPLE_F32: n_audio_sample = n_audio_sample::F32;
/// 流れの形式。channel の順は WAVE と同じ（左前、右前、中央、低音、左後、右後、左と右の中央寄り、後ろの中央、左横、右横と
/// 続く）。出口と数が同じならそのまま出し、違えば左右に混ぜる。名前の無い位置の channel は混ぜない。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_format {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 0 より大きい Hz。
    pub rate: u32,
    /// 1 以上。
    pub channels: u16,
    pub sample: n_audio_sample,
}
impl Default for n_audio_format {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_AUDIO_FORMAT_FIRST_BYTES: u32 = 16;
const _: () = assert!(core::mem::size_of::<n_audio_format>() == 16);
const _: () = assert!(core::mem::offset_of!(n_audio_format, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_format, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_audio_format, rate) == 8);
const _: () = assert!(core::mem::offset_of!(n_audio_format, channels) == 12);
const _: () = assert!(core::mem::offset_of!(n_audio_format, sample) == 14);
/// 位置の数え方（audio_stream_state と audio_capture_state の clock）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_clock(pub u32);
impl n_audio_clock {
    /// 出口か入口の装置が言う位置。
    pub const DEVICE: n_audio_clock = n_audio_clock(1 << 0);
    /// 出口が無く、時計で数えた。
    pub const ESTIMATED: n_audio_clock = n_audio_clock(1 << 1);
    /// 遠隔の相手の報告。
    pub const REMOTE: n_audio_clock = n_audio_clock(1 << 2);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_audio_clock = n_audio_clock(7);
    pub const fn contains(self, other: n_audio_clock) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_audio_clock {
    type Output = n_audio_clock;
    fn bitor(self, o: n_audio_clock) -> n_audio_clock {
        n_audio_clock(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_audio_clock {
    type Output = n_audio_clock;
    fn bitand(self, o: n_audio_clock) -> n_audio_clock {
        n_audio_clock(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_audio_clock {
    fn bitor_assign(&mut self, o: n_audio_clock) {
        self.0 |= o.0;
    }
}
pub const N_AUDIO_CLOCK_DEVICE: n_audio_clock = n_audio_clock::DEVICE;
pub const N_AUDIO_CLOCK_ESTIMATED: n_audio_clock = n_audio_clock::ESTIMATED;
pub const N_AUDIO_CLOCK_REMOTE: n_audio_clock = n_audio_clock::REMOTE;
/// 鳴らす流れの今。played_frames と played_at_ns は一組で、出口が位置を最後に報告した時の値。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_stream_state {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// まだ混ぜていない frame。
    pub queued_frames: u32,
    /// 混ぜて出口へ渡し、まだ聞こえていない frame。
    pub device_pending_frames: u32,
    /// 聞こえ終えた frame の数（流れの始めか最後の audio_flush から）。
    pub played_frames: u64,
    /// 書いた frame の数（played_frames と同じ始まりから）。
    pub committed_frames: u64,
    /// 出口の変更や電源の変化で音が途切れると増える。
    pub generation: u32,
    pub clock: n_audio_clock,
    /// 混ぜる時に音が足りなかった回数の累積。
    pub underruns: u64,
    /// 足りなかった時間の累積（ns）。
    pub underrun_ns: u64,
    /// played_frames を読んだ時の単調時計。
    pub played_at_ns: u64,
    /// 出口の時計の、単調時計に対する速さの差（10 億分の 1）。
    pub pace_ppb: i64,
}
impl Default for n_audio_stream_state {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_AUDIO_STREAM_STATE_FIRST_BYTES: u32 = 72;
const _: () = assert!(core::mem::size_of::<n_audio_stream_state>() == 72);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, queued_frames) == 8);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, device_pending_frames) == 12);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, played_frames) == 16);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, committed_frames) == 24);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, generation) == 32);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, clock) == 36);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, underruns) == 40);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, underrun_ns) == 48);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, played_at_ns) == 56);
const _: () = assert!(core::mem::offset_of!(n_audio_stream_state, pace_ppb) == 64);
/// 録る流れの今。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_capture_state {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 読める frame。輪に収まらず上書きされた分は数えない。
    pub available_frames: u32,
    /// 入口の変更や電源の変化で音が途切れると増える。
    pub generation: u32,
    /// 録った frame の数（流れの始めから）。
    pub captured_frames: u64,
    /// 読んだ frame の数。
    pub read_frames: u64,
    /// captured_frames の frame を入口から受けた時の単調時計。
    pub captured_at_ns: u64,
    /// 読まれる前に上書きした frame の累積。
    pub overruns: u64,
    pub clock: n_audio_clock,
    /// 入口から音が来ている。
    pub running: u32,
    /// 録る許しが取り消されて、流れは止まった。
    pub revoked: u32,
    pub reserved_1: u32,
}
impl Default for n_audio_capture_state {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_AUDIO_CAPTURE_STATE_FIRST_BYTES: u32 = 64;
const _: () = assert!(core::mem::size_of::<n_audio_capture_state>() == 64);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, available_frames) == 8);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, generation) == 12);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, captured_frames) == 16);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, read_frames) == 24);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, captured_at_ns) == 32);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, overruns) == 40);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, clock) == 48);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, running) == 52);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, revoked) == 56);
const _: () = assert!(core::mem::offset_of!(n_audio_capture_state, reserved_1) == 60);
/// 鳴らす流れ。輪は 48 kHz で約 170 ms を持つ。
#[repr(C)]
pub struct n_audio_stream {
    _opaque: [u8; 0],
}
/// 録る流れ。
#[repr(C)]
pub struct n_audio_capture {
    _opaque: [u8; 0],
}
/// 出口と入口の種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_kind(pub u32);
impl n_audio_kind {
    pub const SPEAKER: n_audio_kind = n_audio_kind(0);
    pub const HEADPHONE: n_audio_kind = n_audio_kind(1);
    pub const LINE: n_audio_kind = n_audio_kind(2);
    pub const DISPLAY: n_audio_kind = n_audio_kind(3);
    pub const DIGITAL: n_audio_kind = n_audio_kind(4);
    /// 遠隔デスクトップの相手。
    pub const REMOTE: n_audio_kind = n_audio_kind(5);
    pub const OTHER: n_audio_kind = n_audio_kind(6);
    pub const MICROPHONE: n_audio_kind = n_audio_kind(7);
}
pub const N_AUDIO_KIND_SPEAKER: n_audio_kind = n_audio_kind::SPEAKER;
pub const N_AUDIO_KIND_HEADPHONE: n_audio_kind = n_audio_kind::HEADPHONE;
pub const N_AUDIO_KIND_LINE: n_audio_kind = n_audio_kind::LINE;
pub const N_AUDIO_KIND_DISPLAY: n_audio_kind = n_audio_kind::DISPLAY;
pub const N_AUDIO_KIND_DIGITAL: n_audio_kind = n_audio_kind::DIGITAL;
pub const N_AUDIO_KIND_REMOTE: n_audio_kind = n_audio_kind::REMOTE;
pub const N_AUDIO_KIND_OTHER: n_audio_kind = n_audio_kind::OTHER;
pub const N_AUDIO_KIND_MICROPHONE: n_audio_kind = n_audio_kind::MICROPHONE;
/// 刺す口に物が刺さっているか。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_jack(pub u32);
impl n_audio_jack {
    /// 分からない。つながったままの装置も none。
    pub const NONE: n_audio_jack = n_audio_jack(0);
    pub const EMPTY: n_audio_jack = n_audio_jack(1);
    pub const PLUGGED: n_audio_jack = n_audio_jack(2);
}
pub const N_AUDIO_JACK_NONE: n_audio_jack = n_audio_jack::NONE;
pub const N_AUDIO_JACK_EMPTY: n_audio_jack = n_audio_jack::EMPTY;
pub const N_AUDIO_JACK_PLUGGED: n_audio_jack = n_audio_jack::PLUGGED;
/// 出入口の先の物のつながり方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_connectivity(pub u32);
impl n_audio_connectivity {
    /// 刺す口。刺さった物は jack が言う。
    pub const JACK: n_audio_connectivity = n_audio_connectivity(0);
    /// つながったままの装置（内蔵のスピーカーとマイク、USB の音の装置、遠隔の相手）。
    pub const FIXED: n_audio_connectivity = n_audio_connectivity(1);
    /// 内蔵の装置と刺す口の両方。jack は刺す口のこと。
    pub const JACK_AND_FIXED: n_audio_connectivity = n_audio_connectivity(2);
}
pub const N_AUDIO_CONNECTIVITY_JACK: n_audio_connectivity = n_audio_connectivity::JACK;
pub const N_AUDIO_CONNECTIVITY_FIXED: n_audio_connectivity = n_audio_connectivity::FIXED;
pub const N_AUDIO_CONNECTIVITY_JACK_AND_FIXED: n_audio_connectivity = n_audio_connectivity::JACK_AND_FIXED;
/// 刺す口の色。人が同じ形の口を見分ける印。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_color(pub u32);
impl n_audio_color {
    pub const UNKNOWN: n_audio_color = n_audio_color(0);
    pub const BLACK: n_audio_color = n_audio_color(1);
    pub const GREY: n_audio_color = n_audio_color(2);
    pub const BLUE: n_audio_color = n_audio_color(3);
    pub const GREEN: n_audio_color = n_audio_color(4);
    pub const RED: n_audio_color = n_audio_color(5);
    pub const ORANGE: n_audio_color = n_audio_color(6);
    pub const YELLOW: n_audio_color = n_audio_color(7);
    pub const PURPLE: n_audio_color = n_audio_color(8);
    pub const PINK: n_audio_color = n_audio_color(9);
    pub const WHITE: n_audio_color = n_audio_color(10);
    pub const OTHER: n_audio_color = n_audio_color(11);
}
pub const N_AUDIO_COLOR_UNKNOWN: n_audio_color = n_audio_color::UNKNOWN;
pub const N_AUDIO_COLOR_BLACK: n_audio_color = n_audio_color::BLACK;
pub const N_AUDIO_COLOR_GREY: n_audio_color = n_audio_color::GREY;
pub const N_AUDIO_COLOR_BLUE: n_audio_color = n_audio_color::BLUE;
pub const N_AUDIO_COLOR_GREEN: n_audio_color = n_audio_color::GREEN;
pub const N_AUDIO_COLOR_RED: n_audio_color = n_audio_color::RED;
pub const N_AUDIO_COLOR_ORANGE: n_audio_color = n_audio_color::ORANGE;
pub const N_AUDIO_COLOR_YELLOW: n_audio_color = n_audio_color::YELLOW;
pub const N_AUDIO_COLOR_PURPLE: n_audio_color = n_audio_color::PURPLE;
pub const N_AUDIO_COLOR_PINK: n_audio_color = n_audio_color::PINK;
pub const N_AUDIO_COLOR_WHITE: n_audio_color = n_audio_color::WHITE;
pub const N_AUDIO_COLOR_OTHER: n_audio_color = n_audio_color::OTHER;
/// 出入口が機械のどこにあるか。装置が自分で言う場所で、言わなければ unknown（画面の音は unknown）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_place(pub u32);
impl n_audio_place {
    pub const UNKNOWN: n_audio_place = n_audio_place(0);
    /// 本体の背面。
    pub const REAR: n_audio_place = n_audio_place(1);
    pub const FRONT: n_audio_place = n_audio_place(2);
    pub const LEFT: n_audio_place = n_audio_place(3);
    pub const RIGHT: n_audio_place = n_audio_place(4);
    pub const TOP: n_audio_place = n_audio_place(5);
    pub const BOTTOM: n_audio_place = n_audio_place(6);
    pub const DRIVE_BAY: n_audio_place = n_audio_place(7);
    /// 本体の中。蓋を開けないと届かない（内蔵のスピーカーなど）。
    pub const INSIDE: n_audio_place = n_audio_place(8);
    /// 本体と別の箱（ドッキングステーションなど）。
    pub const DOCK: n_audio_place = n_audio_place(9);
    /// 持ち運ぶ機械の蓋。
    pub const LID: n_audio_place = n_audio_place(10);
}
pub const N_AUDIO_PLACE_UNKNOWN: n_audio_place = n_audio_place::UNKNOWN;
pub const N_AUDIO_PLACE_REAR: n_audio_place = n_audio_place::REAR;
pub const N_AUDIO_PLACE_FRONT: n_audio_place = n_audio_place::FRONT;
pub const N_AUDIO_PLACE_LEFT: n_audio_place = n_audio_place::LEFT;
pub const N_AUDIO_PLACE_RIGHT: n_audio_place = n_audio_place::RIGHT;
pub const N_AUDIO_PLACE_TOP: n_audio_place = n_audio_place::TOP;
pub const N_AUDIO_PLACE_BOTTOM: n_audio_place = n_audio_place::BOTTOM;
pub const N_AUDIO_PLACE_DRIVE_BAY: n_audio_place = n_audio_place::DRIVE_BAY;
pub const N_AUDIO_PLACE_INSIDE: n_audio_place = n_audio_place::INSIDE;
pub const N_AUDIO_PLACE_DOCK: n_audio_place = n_audio_place::DOCK;
pub const N_AUDIO_PLACE_LID: n_audio_place = n_audio_place::LID;
/// 刺す口の形。人に見せる名前を分けるものだけ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_connector(pub u32);
impl n_audio_connector {
    pub const UNKNOWN: n_audio_connector = n_audio_connector(0);
    /// デジタルなら同軸。
    pub const RCA: n_audio_connector = n_audio_connector(1);
    pub const OPTICAL: n_audio_connector = n_audio_connector(2);
    pub const HDMI: n_audio_connector = n_audio_connector(3);
    pub const DISPLAYPORT: n_audio_connector = n_audio_connector(4);
}
pub const N_AUDIO_CONNECTOR_UNKNOWN: n_audio_connector = n_audio_connector::UNKNOWN;
pub const N_AUDIO_CONNECTOR_RCA: n_audio_connector = n_audio_connector::RCA;
pub const N_AUDIO_CONNECTOR_OPTICAL: n_audio_connector = n_audio_connector::OPTICAL;
pub const N_AUDIO_CONNECTOR_HDMI: n_audio_connector = n_audio_connector::HDMI;
pub const N_AUDIO_CONNECTOR_DISPLAYPORT: n_audio_connector = n_audio_connector::DISPLAYPORT;
/// 鳴らすか録るか。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_direction(pub u32);
impl n_audio_direction {
    pub const OUTPUT: n_audio_direction = n_audio_direction(0);
    pub const INPUT: n_audio_direction = n_audio_direction(1);
}
pub const N_AUDIO_DIRECTION_OUTPUT: n_audio_direction = n_audio_direction::OUTPUT;
pub const N_AUDIO_DIRECTION_INPUT: n_audio_direction = n_audio_direction::INPUT;
/// 装置の形式：rate の Hz、channels の数、bits の標本が container byte の中で左に寄る。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_device_format {
    pub rate: u32,
    pub channels: u16,
    pub bits: u8,
    pub container: u8,
}
impl Default for n_audio_device_format {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_audio_device_format>() == 8);
const _: () = assert!(core::mem::offset_of!(n_audio_device_format, rate) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_device_format, channels) == 4);
const _: () = assert!(core::mem::offset_of!(n_audio_device_format, bits) == 6);
const _: () = assert!(core::mem::offset_of!(n_audio_device_format, container) == 7);
/// 標本の大きさ：bits の標本が container byte の中で左に寄る。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_size {
    pub bits: u8,
    pub container: u8,
}
impl Default for n_audio_size {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_audio_size>() == 2);
const _: () = assert!(core::mem::offset_of!(n_audio_size, bits) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_size, container) == 1);
/// 出入口の一覧のスナップショット。項の文と並びはこのオブジェクトの中を指し、放すまで有効。
#[repr(C)]
pub struct n_audio_port_list {
    _opaque: [u8; 0],
}
/// 出入口一つと、サービスの今の決め。形式は rates、sizes、channels の範囲の組で、どの組も開ける。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_port {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 開くときの形式（選んだものか既定）。
    pub format: n_audio_device_format,
    /// 申告の間変わらず、使い直さない。
    pub id: u32,
    pub direction: n_audio_direction,
    pub kind: n_audio_kind,
    pub jack: n_audio_jack,
    pub connectivity: n_audio_connectivity,
    pub place: n_audio_place,
    /// 刺さった物で変わる。
    pub connector: n_audio_connector,
    pub color: n_audio_color,
    /// 偽：開けない（装置が止まっている）。
    pub available: u32,
    /// 今これが使われている（出口は鳴らし、入口は録る入口として選ばれている）。
    pub playing: u32,
    /// 止めた後に動かすと、受け手が音を出し始めるまで 1 秒を超えることがある（時計の止まるデジタルの出口）。
    pub slow_restart: u32,
    pub channels_low: u32,
    pub channels_high: u32,
    pub reserved_1: u32,
    /// 開ける率（Hz、小さい順）。
    pub rates: *const u32,
    pub rates_count: u64,
    /// 開ける標本の大きさ（小さい順）。
    pub sizes: *const n_audio_size,
    pub sizes_count: u64,
    /// 相手が名乗る名前（画面の製品名、遠隔の相手の機械の名前）。言語によらない。無ければ空。
    pub peer: *const u8,
    pub peer_bytes: u64,
    /// 起動をまたいで同じ語。設定の装置の鍵にする。
    pub key: *const u8,
    pub key_bytes: u64,
    /// 人に見せる名前。一覧を取った時の言語で、種類、場所、色、刺す口、相手の名前から組み、同じ名前が一覧に二つ以上
    /// あれば番号を足す。
    pub label: *const u8,
    pub label_bytes: u64,
}
impl Default for n_audio_port {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_AUDIO_PORT_FIRST_BYTES: u32 = 152;
const _: () = assert!(core::mem::size_of::<n_audio_port>() == 152);
const _: () = assert!(core::mem::offset_of!(n_audio_port, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_port, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_audio_port, format) == 8);
const _: () = assert!(core::mem::offset_of!(n_audio_port, id) == 16);
const _: () = assert!(core::mem::offset_of!(n_audio_port, direction) == 20);
const _: () = assert!(core::mem::offset_of!(n_audio_port, kind) == 24);
const _: () = assert!(core::mem::offset_of!(n_audio_port, jack) == 28);
const _: () = assert!(core::mem::offset_of!(n_audio_port, connectivity) == 32);
const _: () = assert!(core::mem::offset_of!(n_audio_port, place) == 36);
const _: () = assert!(core::mem::offset_of!(n_audio_port, connector) == 40);
const _: () = assert!(core::mem::offset_of!(n_audio_port, color) == 44);
const _: () = assert!(core::mem::offset_of!(n_audio_port, available) == 48);
const _: () = assert!(core::mem::offset_of!(n_audio_port, playing) == 52);
const _: () = assert!(core::mem::offset_of!(n_audio_port, slow_restart) == 56);
const _: () = assert!(core::mem::offset_of!(n_audio_port, channels_low) == 60);
const _: () = assert!(core::mem::offset_of!(n_audio_port, channels_high) == 64);
const _: () = assert!(core::mem::offset_of!(n_audio_port, reserved_1) == 68);
const _: () = assert!(core::mem::offset_of!(n_audio_port, rates) == 72);
const _: () = assert!(core::mem::offset_of!(n_audio_port, sizes) == 88);
const _: () = assert!(core::mem::offset_of!(n_audio_port, peer) == 104);
const _: () = assert!(core::mem::offset_of!(n_audio_port, key) == 120);
const _: () = assert!(core::mem::offset_of!(n_audio_port, label) == 136);
/// 録る許しの状態。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_audio_permit_state(pub u32);
impl n_audio_permit_state {
    /// 初めて開こうとして、まだ決まっていない。
    pub const ASKED: n_audio_permit_state = n_audio_permit_state(0);
    pub const ALLOWED: n_audio_permit_state = n_audio_permit_state(1);
    pub const REFUSED: n_audio_permit_state = n_audio_permit_state(2);
}
pub const N_AUDIO_PERMIT_STATE_ASKED: n_audio_permit_state = n_audio_permit_state::ASKED;
pub const N_AUDIO_PERMIT_STATE_ALLOWED: n_audio_permit_state = n_audio_permit_state::ALLOWED;
pub const N_AUDIO_PERMIT_STATE_REFUSED: n_audio_permit_state = n_audio_permit_state::REFUSED;
/// 録る許し一つ：利用者 user のプログラム program（起動をまたいで同じ番号）の状態。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_audio_permit_entry {
    pub user: u32,
    pub state: n_audio_permit_state,
    pub program: u64,
}
impl Default for n_audio_permit_entry {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_audio_permit_entry>() == 16);
const _: () = assert!(core::mem::offset_of!(n_audio_permit_entry, user) == 0);
const _: () = assert!(core::mem::offset_of!(n_audio_permit_entry, state) == 4);
const _: () = assert!(core::mem::offset_of!(n_audio_permit_entry, program) == 8);
unsafe extern "C" {
    /// format の鳴らす流れを開く。流れは format のまま受け、サービスが選んだ出口の形式へ変える。
    pub fn n_audio_open(format: *const n_audio_format, result: *mut *mut n_audio_stream) -> n_result;
    /// frames（format の frame を並べたもの。byte の数は frame の大きさの倍数）のうち輪に収まる分を写し、写した frame の数を
    /// 返す。空きが無ければ until まで空きを待つ（until が過ぎていれば待たない）。サービスが起き直した時は、接続し直して数を
    /// 続ける。
    pub fn n_audio_submit(stream: *mut n_audio_stream, frames: *const u8, frames_count: usize, until: u64) -> n_result;
    /// 流れの今を state に書く。鳴っている間は呼び出しが無い。
    pub fn n_audio_stream_status(stream: *mut n_audio_stream, state: *mut n_audio_stream_state) -> n_result;
    /// 書いた音と、出口へ渡してまだ鳴り始めていない音を捨てる。戻った時には捨ててある。
    pub fn n_audio_flush(stream: *mut n_audio_stream) -> n_result;
    /// 流れを閉じる。書いた音が鳴り終わるまで（出口が居なくなればそこまで）待ってから戻る。
    pub fn n_audio_close(stream: *mut n_audio_stream);
    /// 鳴らす出口と、それぞれの今の決め（audio_port）の一覧を取る。
    pub fn n_audio_outputs(result: *mut *mut n_audio_port_list) -> n_result;
    /// 録る入口の一覧を取る（playing は今の入口）。
    pub fn n_audio_inputs(result: *mut *mut n_audio_port_list) -> n_result;
    /// 一覧の項の数。
    pub fn n_audio_port_list_count(list: *mut n_audio_port_list) -> usize;
    /// 一覧の index の項を port に書く。index が数を超えれば not_found。
    pub fn n_audio_port_list_item(list: *mut n_audio_port_list, index: usize, port: *mut n_audio_port) -> n_result;
    /// 一覧を放す。
    pub fn n_audio_port_list_release(list: *mut n_audio_port_list);
    /// 鳴らしている出口の名前（audio_port の label）を name に写し、全部の byte の数を返す。鳴らしている出口が無ければ
    /// not_found。
    pub fn n_audio_output_name(name: *mut u8, name_capacity: usize) -> n_result;
    /// 録る入口の名前（audio_output_name と同じ形）。
    pub fn n_audio_input_name(name: *mut u8, name_capacity: usize) -> n_result;
    /// 出口と入口の一覧（audio_outputs と audio_inputs が返すもの）の見張りを開く。変わるたびに見張りが受け取れる。音量と
    /// 消音の変化は設定の見張りで知る。
    pub fn n_audio_watch(result: *mut n_channel) -> n_result;
    /// 見張りに溜まった知らせを全部取り、その数を返す。知らせが無ければ not_ready。
    pub fn n_audio_watch_take(watch: n_channel) -> n_result;
    /// format の録る流れを開く。止まった流れで始まり、audio_capture_start で録り始める。録るには許しが要る：許しが無ければ
    /// denied で、初めて開こうとしたプログラムは許しを問う一覧に載る（audio_permits）。
    pub fn n_audio_capture_open(format: *const n_audio_format, result: *mut *mut n_audio_capture) -> n_result;
    /// 録り始める。入口が一つも無ければ not_found。
    pub fn n_audio_capture_start(capture: *mut n_audio_capture) -> n_result;
    /// 録るのを止める。輪に残った分は読める。
    pub fn n_audio_capture_stop(capture: *mut n_audio_capture) -> n_result;
    /// 録った音を frames（format の frame を並べる場所。byte の数は frame の大きさの倍数）に写し、写した frame の数を返す。
    /// 読める音が無ければ until まで待つ（until が過ぎていれば待たない）。録り始めていなければ not_ready、許しが取り消されて
    /// いれば denied。サービスが起き直した時は、輪に残った音を読み終えてから接続し直し、録った frame の数を続ける。
    pub fn n_audio_capture_read(capture: *mut n_audio_capture, frames: *mut u8, frames_capacity: usize, until: u64) -> n_result;
    /// 録る流れの今を state に書く。
    pub fn n_audio_capture_status(capture: *mut n_audio_capture, state: *mut n_audio_capture_state) -> n_result;
    /// 録る流れを閉じる。
    pub fn n_audio_capture_close(capture: *mut n_audio_capture);
    /// 録る許しの一覧を permits に書き、全部の数を返す。システムの身元の呼び手だけ（ほかは denied）。
    pub fn n_audio_permits(permits: *mut n_audio_permit_entry, permits_capacity: usize) -> n_result;
    /// 利用者 user のプログラム program の録る許しを state にする。asked にすると許しの記録を消す。allowed でなくなった相手の
    /// 録る流れは止まる。システムの身元の呼び手だけ（ほかは denied）。決めた者は同じ内容を利用者の設定 audio_permits に
    /// audio_permits_encode の書式で書き、起動をまたいで残す。
    pub fn n_audio_permit(user: u32, program: u64, state: n_audio_permit_state) -> n_result;
    /// 設定 audio_permits の値の書式で、permits のうち利用者 user の allowed と refused を text に一行ずつ書き、全部の byte の数を
    /// 返す。行は 16 桁の小文字の 16 進数（プログラムの番号）、空白一つ、状態（A：allowed、R：refused）、改行。asked は問いの
    /// 途中の状態なので書かない。容量に収まる行だけを書く。
    pub fn n_audio_permits_encode(permits: *const n_audio_permit_entry, permits_count: usize, user: u32, text: *mut u8, text_capacity: usize) -> n_result;
    /// 設定 audio_permits の値 text を読み、利用者 user の許しとして permits に書き、全部の数を返す。壊れた行は読み飛ばす。
    pub fn n_audio_permits_decode(text: *const u8, text_bytes: usize, user: u32, permits: *mut n_audio_permit_entry, permits_capacity: usize) -> n_result;
}

// ---- channel ----

/// 身元の級。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_class(pub u32);
impl n_class {
    pub const USER: n_class = n_class(0);
    pub const ADMIN: n_class = n_class(1);
    pub const SYSTEM: n_class = n_class(2);
}
pub const N_CLASS_USER: n_class = n_class::USER;
pub const N_CLASS_ADMIN: n_class = n_class::ADMIN;
pub const N_CLASS_SYSTEM: n_class = n_class::SYSTEM;
/// カーネルが証明するプロセスの身元。アプリは書けない。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_identity {
    /// 利用者の番号。0 はシステム。
    pub user: u32,
    /// セッションの番号。0 はセッションの外。
    pub session: u32,
    pub class: n_class,
    pub reserved: u32,
    /// プログラムの番号：世代の登録簿の項から決まり、更新しても置き場所を変えても変わらない。0 は最初のプロセスだけ。
    pub program: u64,
}
impl Default for n_identity {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_identity>() == 24);
const _: () = assert!(core::mem::offset_of!(n_identity, user) == 0);
const _: () = assert!(core::mem::offset_of!(n_identity, session) == 4);
const _: () = assert!(core::mem::offset_of!(n_identity, class) == 8);
const _: () = assert!(core::mem::offset_of!(n_identity, reserved) == 12);
const _: () = assert!(core::mem::offset_of!(n_identity, program) == 16);
/// channel_receive の選び。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_channel_receive_options(pub u32);
impl n_channel_receive_options {
    /// 次のメッセージを残し、その大きさだけを返す（添え物も受けない）。
    pub const PEEK: n_channel_receive_options = n_channel_receive_options(1 << 1);
    /// 次のメッセージを容量までコピーして捨て、添え物を閉じ、全部の大きさを返す。
    pub const DISCARD: n_channel_receive_options = n_channel_receive_options(1 << 2);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_channel_receive_options = n_channel_receive_options(6);
    pub const fn contains(self, other: n_channel_receive_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_channel_receive_options {
    type Output = n_channel_receive_options;
    fn bitor(self, o: n_channel_receive_options) -> n_channel_receive_options {
        n_channel_receive_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_channel_receive_options {
    type Output = n_channel_receive_options;
    fn bitand(self, o: n_channel_receive_options) -> n_channel_receive_options {
        n_channel_receive_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_channel_receive_options {
    fn bitor_assign(&mut self, o: n_channel_receive_options) {
        self.0 |= o.0;
    }
}
pub const N_CHANNEL_RECEIVE_OPTIONS_PEEK: n_channel_receive_options = n_channel_receive_options::PEEK;
pub const N_CHANNEL_RECEIVE_OPTIONS_DISCARD: n_channel_receive_options = n_channel_receive_options::DISCARD;
/// channel_receive_from が書くメッセージの記録。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_channel_message {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 添え物のハンドル。無い時と peek、discard では -1。
    pub attached: n_handle,
    pub reserved_1: u32,
    /// 送った時のアプリの識別子（カーネルが証明する）。一つのアプリのスレッドは、接続と渡された端をまたいでも同じ値。
    pub sender_app: u64,
}
impl Default for n_channel_message {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_CHANNEL_MESSAGE_FIRST_BYTES: u32 = 24;
const _: () = assert!(core::mem::size_of::<n_channel_message>() == 24);
const _: () = assert!(core::mem::offset_of!(n_channel_message, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_channel_message, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_channel_message, attached) == 8);
const _: () = assert!(core::mem::offset_of!(n_channel_message, reserved_1) == 12);
const _: () = assert!(core::mem::offset_of!(n_channel_message, sender_app) == 16);
unsafe extern "C" {
    /// チャネルの組を作り、片方を返して、もう片方を other に書く。
    pub fn n_channel_pair(other: *mut n_channel, result: *mut n_channel) -> n_result;
    /// data を一つのメッセージとして送る。attach（負は無し）は文書、共有のページ、能力、GPU の fence と buffer、チャネルの端の
    /// どれかのハンドルで、メッセージと一緒に渡り、相手に新しいハンドルとして着く。
    pub fn n_channel_send(channel: n_channel, data: *const u8, data_count: usize, attach: n_handle) -> n_result;
    /// メッセージを一つ受けて data にコピーし、その byte の数を返す。メッセージが data より大きければ、受けずに大きさだけを返す
    /// （discard を除く）。添え物は attached に着き、無ければ -1。メッセージが無ければ not_ready。
    pub fn n_channel_receive(channel: n_channel, data: *mut u8, data_capacity: usize, attached: *mut n_handle, options: n_channel_receive_options) -> n_result;
    /// channel_receive と同じだが、添え物と送り手を message に書く。peek は添え物を受けずに送り手を見せる。
    pub fn n_channel_receive_from(channel: n_channel, data: *mut u8, data_capacity: usize, message: *mut n_channel_message, options: n_channel_receive_options) -> n_result;
    /// メッセージが来るか、相手が全部閉じるか、until まで待つ。
    pub fn n_channel_wait(channel: n_channel, until: u64) -> n_result;
    /// channel のもう一端の、カーネルが証明した身元。
    pub fn n_channel_peer(channel: n_channel, identity: *mut n_identity) -> n_result;
    /// このプロセスの身元。
    pub fn n_identity_self(identity: *mut n_identity) -> n_result;
    /// このプロセスのアプリの身元の文字列（"<発行者>.<アプリ>"）を name にコピーし、全部の byte の数を返す。身元はプロセスの
    /// 身元のプログラムの番号で登録簿から引く。登録されていないプログラムには無く not_found。
    pub fn n_program_identity(name: *mut u8, name_capacity: usize) -> n_result;
    /// 名前のサービスへのチャネルを返す。名前はサービスの管理者が決める（カーネルは覚えない）。管理者が断れば closed。
    pub fn n_service_connect(name: *const u8, name_bytes: usize, result: *mut n_channel) -> n_result;
    /// 名前をサービスの管理者に申し込み、受け口を返す。受け口を全部閉じると名前は消える。
    pub fn n_service_listen(name: *const u8, name_bytes: usize, result: *mut n_channel) -> n_result;
    /// 受け口へ新しいチャネルの組の片方を送り、もう片方を返す。
    pub fn n_inlet_connect(inlet: n_channel, result: *mut n_channel) -> n_result;
    /// 受け口から次の端を受ける。無ければ not_ready、送る側が全部閉じれば closed。受け口を受ける側が閉じると、待つ端も閉じる。
    pub fn n_inlet_accept(inlet: n_channel, result: *mut n_channel) -> n_result;
}

// ---- device ----

/// どの装置も持つ性質：バスの名前（下の device_bus_*）。
pub const N_DEVICE_PROPERTY_BUS: u32 = 1751215105;
/// 根。
pub const N_DEVICE_BUS_ROOT: u32 = 1919905536;
/// PCI の機能（PCI Express Base 6.0 の 7.5.1 の構成の頭）。
pub const N_DEVICE_BUS_PCI: u32 = 1885563136;
pub const N_DEVICE_PCI_VENDOR: u32 = 1885563137;
pub const N_DEVICE_PCI_DEVICE: u32 = 1885563138;
/// 24 bit の class code（class、subclass、prog-if）。
pub const N_DEVICE_PCI_CLASS: u32 = 1885563139;
pub const N_DEVICE_PCI_REVISION: u32 = 1885563140;
pub const N_DEVICE_PCI_SUBSYSTEM_VENDOR: u32 = 1885563141;
pub const N_DEVICE_PCI_SUBSYSTEM: u32 = 1885563142;
/// 機能の住所を一語で：segment 16 bit、bus 8 bit、device 5 bit、function 3 bit（ARI の機能は devfn の 8 bit 全部）。
pub const N_DEVICE_PCI_ADDRESS: u32 = 1885563143;
/// SR-IOV の VF なら 1。
pub const N_DEVICE_PCI_VIRTUAL: u32 = 1885563144;
/// 起動の画面（firmware が組んで OS へ渡した画面。バス device_bus_fixed の装置 "boot-screen" の性質）。
/// 画素の記憶を資源に持つ装置の台帳の id。画素の記憶が RAM にある画面には無い。
pub const N_DEVICE_SCREEN_OWNER: u32 = 1935897089;
pub const N_DEVICE_SCREEN_WIDTH: u32 = 1935897090;
pub const N_DEVICE_SCREEN_HEIGHT: u32 = 1935897091;
pub const N_DEVICE_SCREEN_PITCH: u32 = 1935897092;
/// 画素の形式。
pub const N_DEVICE_SCREEN_FORMAT: u32 = 1935897093;
/// 画素の記憶の物理の番地。
pub const N_DEVICE_SCREEN_ADDRESS: u32 = 1935897094;
/// 画素の記憶の byte の数（pitch × height）。
pub const N_DEVICE_SCREEN_SIZE: u32 = 1935897095;
/// USB の装置。装置は上の hub の port の子で、根の hub の装置は制御器の機能の子。
pub const N_DEVICE_BUS_USB: u32 = 1970496000;
/// USB の interface。装置の子で、級と番号のほかに装置の vendor・product・速さを持つ。
pub const N_DEVICE_BUS_USB_INTERFACE: u32 = 1970497792;
pub const N_DEVICE_USB_VENDOR: u32 = 1970496001;
pub const N_DEVICE_USB_PRODUCT: u32 = 1970496002;
pub const N_DEVICE_USB_RELEASE: u32 = 1970496003;
/// 24 bit：class、subclass、protocol。装置か interface の。
pub const N_DEVICE_USB_CLASS: u32 = 1970496004;
pub const N_DEVICE_USB_INTERFACE: u32 = 1970496005;
/// device_usb_speed の値。
pub const N_DEVICE_USB_SPEED: u32 = 1970496006;
/// USB の装置の速さ（USB 2.0 の 4.2.1、USB 3.2 の 3.2.1）。値は速さの順。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_usb_speed_value(pub u32);
impl n_device_usb_speed_value {
    /// 1.5 Mb/s。
    pub const LOW: n_device_usb_speed_value = n_device_usb_speed_value(0);
    /// 12 Mb/s。
    pub const FULL: n_device_usb_speed_value = n_device_usb_speed_value(1);
    /// 480 Mb/s。
    pub const HIGH: n_device_usb_speed_value = n_device_usb_speed_value(2);
    pub const GEN1X1: n_device_usb_speed_value = n_device_usb_speed_value(3);
    pub const GEN1X2: n_device_usb_speed_value = n_device_usb_speed_value(4);
    pub const GEN2X1: n_device_usb_speed_value = n_device_usb_speed_value(5);
    pub const GEN2X2: n_device_usb_speed_value = n_device_usb_speed_value(6);
}
pub const N_DEVICE_USB_SPEED_VALUE_LOW: n_device_usb_speed_value = n_device_usb_speed_value::LOW;
pub const N_DEVICE_USB_SPEED_VALUE_FULL: n_device_usb_speed_value = n_device_usb_speed_value::FULL;
pub const N_DEVICE_USB_SPEED_VALUE_HIGH: n_device_usb_speed_value = n_device_usb_speed_value::HIGH;
pub const N_DEVICE_USB_SPEED_VALUE_GEN1X1: n_device_usb_speed_value = n_device_usb_speed_value::GEN1X1;
pub const N_DEVICE_USB_SPEED_VALUE_GEN1X2: n_device_usb_speed_value = n_device_usb_speed_value::GEN1X2;
pub const N_DEVICE_USB_SPEED_VALUE_GEN2X1: n_device_usb_speed_value = n_device_usb_speed_value::GEN2X1;
pub const N_DEVICE_USB_SPEED_VALUE_GEN2X2: n_device_usb_speed_value = n_device_usb_speed_value::GEN2X2;
/// HID の装置（HID 1.11）。transport（USB、I2C、利用者の空間）の装置の子。
pub const N_DEVICE_BUS_HID: u32 = 1751737344;
pub const N_DEVICE_HID_VENDOR: u32 = 1751737345;
pub const N_DEVICE_HID_PRODUCT: u32 = 1751737346;
pub const N_DEVICE_HID_VERSION: u32 = 1751737347;
/// 一番上の collection の (usage page << 16 | usage)。複数ありうる。
pub const N_DEVICE_HID_USAGE: u32 = 1751737348;
/// report の記述子の byte。
pub const N_DEVICE_HID_DESCRIPTOR: u32 = 1751737349;
/// transport の装置のバスの名前。
pub const N_DEVICE_HID_TRANSPORT: u32 = 1751737350;
/// transport が知る入力の report の最大の頻度（毎秒）。知らなければ無い。
pub const N_DEVICE_HID_RATE: u32 = 1751737351;
/// HDA の codec の機能群（HDA 1.0a の 7.3.4.1、7.3.4.4）。HDA の制御器の実装が出す。
pub const N_DEVICE_BUS_HDA: u32 = 1751408896;
/// Vendor ID の上の 16 bit。
pub const N_DEVICE_HDA_VENDOR: u32 = 1751408897;
/// Vendor ID の下の 16 bit。
pub const N_DEVICE_HDA_DEVICE: u32 = 1751408898;
pub const N_DEVICE_HDA_SUBSYSTEM: u32 = 1751408899;
pub const N_DEVICE_HDA_REVISION: u32 = 1751408900;
/// Function Group Type の Node Type：1 audio、2 modem。
pub const N_DEVICE_HDA_GROUP: u32 = 1751408901;
/// codec の番地（0 から 14）。
pub const N_DEVICE_HDA_ADDRESS: u32 = 1751408902;
/// ACPI の名前空間の節（Device と ThermalZone）。
pub const N_DEVICE_BUS_ACPI: u32 = 1633906688;
/// _HID と _CID の字の byte。_CID は複数ありうる。
pub const N_DEVICE_ACPI_ID: u32 = 1633906689;
pub const N_DEVICE_ACPI_UID: u32 = 1633906690;
/// 名前空間の道（"\_SB.PCI0.GPP0"）。
pub const N_DEVICE_ACPI_PATH: u32 = 1633906691;
/// TPM 2.0 の装置（MSFT0101）の、ACPI の TPM2 表の Start Method（TCG ACPI Specification 1.5 の 3.2）。
pub const N_DEVICE_ACPI_TPM_START: u32 = 1633906692;
/// TPM2 表の Address of CRB Control Area か FIFO Base Address。
pub const N_DEVICE_ACPI_TPM_CONTROL: u32 = 1633906693;
/// TPM2 表の Start Method Specific Parameters の byte。
pub const N_DEVICE_ACPI_TPM_PARAMS: u32 = 1633906694;
/// 節の種類：device_acpi_kind_*。
pub const N_DEVICE_ACPI_KIND: u32 = 1633906695;
/// Device：_HID か _CID を持つ。
pub const N_DEVICE_ACPI_KIND_DEVICE: u32 = 1;
/// ThermalZone（ACPI 6.5 の 11 章）。
pub const N_DEVICE_ACPI_KIND_THERMAL_ZONE: u32 = 2;
/// WMI（PNP0C14 の装置の _WDG の要素）。PNP0C14 の記録の子。
pub const N_DEVICE_BUS_WMI: u32 = 2003659008;
/// GUID の 16 byte（_WDG の並びのまま）。
pub const N_DEVICE_WMI_GUID: u32 = 2003659009;
/// 2 字の ObjectId。事象には無い。
pub const N_DEVICE_WMI_OBJECT: u32 = 2003659010;
/// 事象の Notify の値。事象だけ。
pub const N_DEVICE_WMI_NOTIFY: u32 = 2003659011;
pub const N_DEVICE_WMI_INSTANCES: u32 = 2003659012;
/// device_wmi_flag_* の bit。
pub const N_DEVICE_WMI_FLAGS: u32 = 2003659013;
/// WCxx で収集の始まりと終わりを知らせる。
pub const N_DEVICE_WMI_FLAG_EXPENSIVE: u32 = 1;
/// データの塊でなく WMxx の方法の組。
pub const N_DEVICE_WMI_FLAG_METHOD: u32 = 2;
/// 塊は一つの ASCIZ の文字列。
pub const N_DEVICE_WMI_FLAG_STRING: u32 = 4;
/// 事象。
pub const N_DEVICE_WMI_FLAG_EVENT: u32 = 8;
/// 機械が最初から持つ物（起動の画面）。名前で引く。
pub const N_DEVICE_BUS_FIXED: u32 = 1718188032;
pub const N_DEVICE_FIXED_NAME: u32 = 1718188033;
/// 実装が提供するものの種類（device_offer の kind）。
pub const N_DEVICE_OFFER_DISK: u32 = 1868981249;
pub const N_DEVICE_OFFER_NET: u32 = 1868983809;
pub const N_DEVICE_OFFER_AUDIO: u32 = 1868980481;
pub const N_DEVICE_OFFER_INPUT: u32 = 1868982529;
pub const N_DEVICE_OFFER_SCREEN: u32 = 1868985089;
pub const N_DEVICE_OFFER_GPU: u32 = 1868982017;
/// 実装の名（台帳の driver と filter の名）の byte の数の上限。
pub const N_DEVICE_DRIVER_MAX: u32 = 47;
/// 割り込みの届け先の CPU が決まっていない（GPIO、子の割り込み）。
pub const N_DEVICE_CPU_ANY: u32 = 4294967295;
/// 装置の状態。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_state(pub u32);
impl n_device_state {
    /// 持ち主が無く、結ぶ実装も無い。
    pub const UNBOUND: n_device_state = n_device_state(0);
    /// 受け渡しの途中か、実装が立ち上げている。
    pub const ATTACHING: n_device_state = n_device_state(1);
    /// 実装、装置を持つプログラム、カーネルの部品か HAL が持っている。
    pub const RUNNING: n_device_state = n_device_state(2);
    /// 持ち主は無い。結んだ実装が持てなかったか止まった。理由は reason。
    pub const FAILED: n_device_state = n_device_state(3);
    /// 持ち主が手放している。
    pub const DETACHING: n_device_state = n_device_state(4);
    /// 持ち主は無い。装置の管理者がプロセスの実装の像を選び、その像の claim を待つ。driver はその像の名。
    pub const WAITING: n_device_state = n_device_state(6);
    /// 装置の管理者が装置を戻している（why）。
    pub const RECOVERING: n_device_state = n_device_state(7);
    /// 持ち主は無い。前の持ち主の後に戻せなかった（why、why_device）。
    pub const UNRECOVERED: n_device_state = n_device_state(8);
    /// 組の claim が一員として押さえている（driver は claim のプログラムの名、why_device は claim した装置）。
    pub const HELD: n_device_state = n_device_state(9);
    /// 持ち主は無い。誰にも渡さない（why）。
    pub const REFUSED: n_device_state = n_device_state(10);
}
pub const N_DEVICE_STATE_UNBOUND: n_device_state = n_device_state::UNBOUND;
pub const N_DEVICE_STATE_ATTACHING: n_device_state = n_device_state::ATTACHING;
pub const N_DEVICE_STATE_RUNNING: n_device_state = n_device_state::RUNNING;
pub const N_DEVICE_STATE_FAILED: n_device_state = n_device_state::FAILED;
pub const N_DEVICE_STATE_DETACHING: n_device_state = n_device_state::DETACHING;
pub const N_DEVICE_STATE_WAITING: n_device_state = n_device_state::WAITING;
pub const N_DEVICE_STATE_RECOVERING: n_device_state = n_device_state::RECOVERING;
pub const N_DEVICE_STATE_UNRECOVERED: n_device_state = n_device_state::UNRECOVERED;
pub const N_DEVICE_STATE_HELD: n_device_state = n_device_state::HELD;
pub const N_DEVICE_STATE_REFUSED: n_device_state = n_device_state::REFUSED;
/// 状態の理由。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_why(pub u32);
impl n_device_why {
    pub const NONE: n_device_why = n_device_why(0);
    /// unbound：バスがこの装置を同じ装置のほかの記録の実装に使わせている。返されると結ぶ。
    pub const BUS_BUSY: n_device_why = n_device_why(1);
    /// unbound：組のほかの一員がプロセスの実装を待つか持つ（why_device）。
    pub const GROUP_CLAIM: n_device_why = n_device_why(2);
    /// unbound：組のほかの一員にカーネルの実装が結ばれている（why_device）。
    pub const GROUP_KERNEL: n_device_why = n_device_why(3);
    /// recovering：戻しの途中。
    pub const RESETTING: n_device_why = n_device_why(4);
    /// recovering：リセットの後、機能が初期化の途中で生きている（PCIe 5.0 の 2.3.1、6.6.2）。
    pub const INITIALIZING: n_device_why = n_device_why(5);
    /// recovering：機械の眠りの間、戻しを止めた。目覚めの後に続ける。
    pub const PAUSED: n_device_why = n_device_why(6);
    /// unrecovered：バスが装置を戻す方法を持たない。
    pub const NO_RESET: n_device_why = n_device_why(7);
    /// unrecovered：範囲のリセットの範囲に外せない持ち主がいる（why_device）。
    pub const SCOPE_HOLDER: n_device_why = n_device_why(8);
    /// unrecovered：上の port の hot-plug を firmware が持つ。
    pub const FIRMWARE_SLOT: n_device_why = n_device_why(9);
    /// unrecovered：範囲に HAL が動かす機械の装置がいる（why_device）。
    pub const MACHINE_BELOW: n_device_why = n_device_why(10);
    /// unrecovered：リセットの後 1.0 s を越えて答えない。
    pub const NO_ANSWER: n_device_why = n_device_why(11);
    /// unrecovered：範囲のリセットを立てても効いた印が出ない。
    pub const RESET_NO_EFFECT: n_device_why = n_device_why(12);
    /// refused：firmware が級の規格の受け渡しで手放さない。
    pub const FIRMWARE_HELD: n_device_why = n_device_why(13);
    /// refused：装置の DMA を安全に通せない。reason にバスの理由。
    pub const DMA_UNSAFE: n_device_why = n_device_why(14);
}
pub const N_DEVICE_WHY_NONE: n_device_why = n_device_why::NONE;
pub const N_DEVICE_WHY_BUS_BUSY: n_device_why = n_device_why::BUS_BUSY;
pub const N_DEVICE_WHY_GROUP_CLAIM: n_device_why = n_device_why::GROUP_CLAIM;
pub const N_DEVICE_WHY_GROUP_KERNEL: n_device_why = n_device_why::GROUP_KERNEL;
pub const N_DEVICE_WHY_RESETTING: n_device_why = n_device_why::RESETTING;
pub const N_DEVICE_WHY_INITIALIZING: n_device_why = n_device_why::INITIALIZING;
pub const N_DEVICE_WHY_PAUSED: n_device_why = n_device_why::PAUSED;
pub const N_DEVICE_WHY_NO_RESET: n_device_why = n_device_why::NO_RESET;
pub const N_DEVICE_WHY_SCOPE_HOLDER: n_device_why = n_device_why::SCOPE_HOLDER;
pub const N_DEVICE_WHY_FIRMWARE_SLOT: n_device_why = n_device_why::FIRMWARE_SLOT;
pub const N_DEVICE_WHY_MACHINE_BELOW: n_device_why = n_device_why::MACHINE_BELOW;
pub const N_DEVICE_WHY_NO_ANSWER: n_device_why = n_device_why::NO_ANSWER;
pub const N_DEVICE_WHY_RESET_NO_EFFECT: n_device_why = n_device_why::RESET_NO_EFFECT;
pub const N_DEVICE_WHY_FIRMWARE_HELD: n_device_why = n_device_why::FIRMWARE_HELD;
pub const N_DEVICE_WHY_DMA_UNSAFE: n_device_why = n_device_why::DMA_UNSAFE;
/// 装置の電源の状態。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_power(pub u32);
impl n_device_power {
    pub const D0: n_device_power = n_device_power(0);
    pub const D3HOT: n_device_power = n_device_power(1);
    pub const D3COLD: n_device_power = n_device_power(2);
}
pub const N_DEVICE_POWER_D0: n_device_power = n_device_power::D0;
pub const N_DEVICE_POWER_D3HOT: n_device_power = n_device_power::D3HOT;
pub const N_DEVICE_POWER_D3COLD: n_device_power = n_device_power::D3COLD;
/// 最後の claim を断った時、装置の要求が claim の物の外へ届いた所。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_reach(pub u32);
impl n_device_reach {
    /// IOMMU が DMA を訳さない：DMA は物理の記憶の全部へ届く。
    pub const PHYSICAL: n_device_reach = n_device_reach(1 << 0);
    /// IOMMU が claim の領域への項の切替えの終わりを確かめない。
    pub const UNCONFIRMED: n_device_reach = n_device_reach(1 << 1);
    /// IOMMU が機能の割り込みの要求を再割り当てすると言えない。
    pub const INTERRUPTS: n_device_reach = n_device_reach(1 << 2);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_device_reach = n_device_reach(7);
    pub const fn contains(self, other: n_device_reach) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_device_reach {
    type Output = n_device_reach;
    fn bitor(self, o: n_device_reach) -> n_device_reach {
        n_device_reach(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_device_reach {
    type Output = n_device_reach;
    fn bitand(self, o: n_device_reach) -> n_device_reach {
        n_device_reach(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_device_reach {
    fn bitor_assign(&mut self, o: n_device_reach) {
        self.0 |= o.0;
    }
}
pub const N_DEVICE_REACH_PHYSICAL: n_device_reach = n_device_reach::PHYSICAL;
pub const N_DEVICE_REACH_UNCONFIRMED: n_device_reach = n_device_reach::UNCONFIRMED;
pub const N_DEVICE_REACH_INTERRUPTS: n_device_reach = n_device_reach::INTERRUPTS;
/// 性質。size が 0 なら value は数。size が正なら value は装置の data の中の位置で、そこから size byte が値。同じ鍵が
/// 複数あってよい（ACPI の _CID）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_property {
    pub key: u32,
    pub size: u32,
    pub value: u64,
}
impl Default for n_device_property {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_property>() == 16);
const _: () = assert!(core::mem::offset_of!(n_device_property, key) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_property, size) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_property, value) == 8);
/// 実装がこの装置で提供するもの（ディスク、NIC、音の出口、画面）。kind は device_offer_*、label は人に見せる短い名。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_offer {
    pub kind: u32,
    pub instance: u32,
    pub label: [u8; 40],
}
impl Default for n_device_offer {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_offer>() == 48);
const _: () = assert!(core::mem::offset_of!(n_device_offer, kind) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_offer, instance) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_offer, label) == 8);
/// filter が機能の実装の上か下か。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_layer_place(pub u32);
impl n_device_layer_place {
    pub const UPPER: n_device_layer_place = n_device_layer_place(1);
    pub const LOWER: n_device_layer_place = n_device_layer_place(2);
}
pub const N_DEVICE_LAYER_PLACE_UPPER: n_device_layer_place = n_device_layer_place::UPPER;
pub const N_DEVICE_LAYER_PLACE_LOWER: n_device_layer_place = n_device_layer_place::LOWER;
/// 装置に重なる実装（filter）の一つ。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_layer {
    pub place: n_device_layer_place,
    /// filter の像の名。
    pub name: [u8; 48],
}
impl Default for n_device_layer {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_layer>() == 52);
const _: () = assert!(core::mem::offset_of!(n_device_layer, place) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_layer, name) == 4);
/// 割り込みの届け方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_interrupt_way(pub u32);
impl n_device_interrupt_way {
    /// message の割り込み（PCI Express の MSI と MSI-X）。
    pub const MESSAGE: n_device_interrupt_way = n_device_interrupt_way(0);
    /// 機械の割り込み制御器の入力の線（ACPI の機械では GSI）。
    pub const LINE: n_device_interrupt_way = n_device_interrupt_way(1);
    /// GPIO の pin の割り込み。
    pub const GPIO: n_device_interrupt_way = n_device_interrupt_way(2);
    /// 親の実装が自分の handler から配る子の割り込み。
    pub const CHILD: n_device_interrupt_way = n_device_interrupt_way(3);
}
pub const N_DEVICE_INTERRUPT_WAY_MESSAGE: n_device_interrupt_way = n_device_interrupt_way::MESSAGE;
pub const N_DEVICE_INTERRUPT_WAY_LINE: n_device_interrupt_way = n_device_interrupt_way::LINE;
pub const N_DEVICE_INTERRUPT_WAY_GPIO: n_device_interrupt_way = n_device_interrupt_way::GPIO;
pub const N_DEVICE_INTERRUPT_WAY_CHILD: n_device_interrupt_way = n_device_interrupt_way::CHILD;
/// 装置の割り込みの一本。数は起動からの累積。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_interrupt {
    /// 装置の中の名。バスが付ける。
    pub name: [u8; 32],
    pub way: n_device_interrupt_way,
    /// 今の届け先の CPU の番号。device_cpu_any は固定の届け先を持たない。
    pub cpu: u32,
    /// IOMMU の割り込みの再割り当てを通る。
    pub remapped: u32,
    pub reserved: u32,
    /// 入口に入った数。
    pub delivered: u64,
    /// handler が自分の事象でないと答えた数。
    pub unanswered: u64,
    /// handler が装置を静められず、線を塞いだまま返した数。
    pub held: u64,
    /// その要求の ID の割り込みの要求を、IOMMU の割り込みの再割り当てが断った数。
    pub faults: u64,
}
impl Default for n_device_interrupt {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_interrupt>() == 80);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, name) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, way) == 32);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, cpu) == 36);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, remapped) == 40);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, reserved) == 44);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, delivered) == 48);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, unanswered) == 56);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, held) == 64);
const _: () = assert!(core::mem::offset_of!(n_device_interrupt, faults) == 72);
/// 台帳の装置の一件（device_ledger_item）。text と並びの欄は写しの中を指し、次の device_ledger_update か写しを放すまで
/// 読める。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_record {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 起動の間、二度と使わない番号。
    pub id: u32,
    /// 親の番号。根の子は根を指す。根の parent は 0。
    pub parent: u32,
    /// この記録が変わった台帳の世代。
    pub generation: u64,
    /// device_property_bus と同じ。
    pub bus: u32,
    pub state: n_device_state,
    /// failed：持てなかったか止まったわけの負の結果コード。refused の dma_unsafe：バスのわけ。unbound と waiting：最後の
    /// claim を断ったわけ（0 は断っていない）。
    pub reason: i32,
    pub power: n_device_power,
    /// 近い NUMA node。-1 は知らない。
    pub node: i32,
    pub reserved_1: u32,
    /// 装置が言う名。空は言わない。
    pub name: *const u8,
    pub name_bytes: u64,
    /// バスの中の場所。
    pub location: *const u8,
    pub location_bytes: u64,
    /// 持っている実装の名。プロセスの実装はプログラムの名。waiting は待つ像の名、held は組の claim のプログラムの名、
    /// unbound で reason が負なら最後に断った claim の名。
    pub driver: *const u8,
    pub driver_bytes: u64,
    /// unbound と waiting で reason が負：最後の claim を断った時に装置の要求が届いた所。
    pub reach: n_device_reach,
    pub why: n_device_why,
    /// 理由の装置の id。0 は無い。
    pub why_device: u32,
    /// waiting で待つ像のマニフェストの役割の bit。ほかの状態では 0。
    pub driver_roles: u32,
    /// waiting で待つ像のマニフェストの能力の bit。ほかの状態では 0。
    pub driver_caps: u64,
    pub properties: *const n_device_property,
    pub properties_count: u64,
    pub offers: *const n_device_offer,
    pub offers_count: u64,
    /// 依存先の装置の id。
    pub depends: *const u32,
    pub depends_count: u64,
    /// 重なる filter。縦の順に下から：下の filter（バスに近い方から）、上の filter（機能の実装に近い方から）。
    pub layers: *const n_device_layer,
    pub layers_count: u64,
    pub interrupts: *const n_device_interrupt,
    pub interrupts_count: u64,
    /// 性質の byte の区画（device_property の value の位置が指す）。
    pub data: *const u8,
    pub data_count: u64,
}
impl Default for n_device_record {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_DEVICE_RECORD_FIRST_BYTES: u32 = 216;
const _: () = assert!(core::mem::size_of::<n_device_record>() == 216);
const _: () = assert!(core::mem::offset_of!(n_device_record, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_record, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_record, id) == 8);
const _: () = assert!(core::mem::offset_of!(n_device_record, parent) == 12);
const _: () = assert!(core::mem::offset_of!(n_device_record, generation) == 16);
const _: () = assert!(core::mem::offset_of!(n_device_record, bus) == 24);
const _: () = assert!(core::mem::offset_of!(n_device_record, state) == 28);
const _: () = assert!(core::mem::offset_of!(n_device_record, reason) == 32);
const _: () = assert!(core::mem::offset_of!(n_device_record, power) == 36);
const _: () = assert!(core::mem::offset_of!(n_device_record, node) == 40);
const _: () = assert!(core::mem::offset_of!(n_device_record, reserved_1) == 44);
const _: () = assert!(core::mem::offset_of!(n_device_record, name) == 48);
const _: () = assert!(core::mem::offset_of!(n_device_record, location) == 64);
const _: () = assert!(core::mem::offset_of!(n_device_record, driver) == 80);
const _: () = assert!(core::mem::offset_of!(n_device_record, reach) == 96);
const _: () = assert!(core::mem::offset_of!(n_device_record, why) == 100);
const _: () = assert!(core::mem::offset_of!(n_device_record, why_device) == 104);
const _: () = assert!(core::mem::offset_of!(n_device_record, driver_roles) == 108);
const _: () = assert!(core::mem::offset_of!(n_device_record, driver_caps) == 112);
const _: () = assert!(core::mem::offset_of!(n_device_record, properties) == 120);
const _: () = assert!(core::mem::offset_of!(n_device_record, offers) == 136);
const _: () = assert!(core::mem::offset_of!(n_device_record, depends) == 152);
const _: () = assert!(core::mem::offset_of!(n_device_record, layers) == 168);
const _: () = assert!(core::mem::offset_of!(n_device_record, interrupts) == 184);
const _: () = assert!(core::mem::offset_of!(n_device_record, data) == 200);
/// 接続の link（ACPI 6.5 の 6.4.3.8.1 GPIO Connection Descriptor、6.4.3.8.2 GenericSerialBus Connection Descriptors）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_link(pub u32);
impl n_device_link {
    pub const GPIO: n_device_link = n_device_link(0);
    pub const I2C: n_device_link = n_device_link(1);
    pub const SPI: n_device_link = n_device_link(2);
    pub const UART: n_device_link = n_device_link(3);
    pub const CSI2: n_device_link = n_device_link(4);
}
pub const N_DEVICE_LINK_GPIO: n_device_link = n_device_link::GPIO;
pub const N_DEVICE_LINK_I2C: n_device_link = n_device_link::I2C;
pub const N_DEVICE_LINK_SPI: n_device_link = n_device_link::SPI;
pub const N_DEVICE_LINK_UART: n_device_link = n_device_link::UART;
pub const N_DEVICE_LINK_CSI2: n_device_link = n_device_link::CSI2;
/// 接続の旗。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_connection_flags(pub u32);
impl n_device_connection_flags {
    /// ほかの装置と分ける（_SHR）。
    pub const SHARED: n_device_connection_flags = n_device_connection_flags(1 << 0);
    /// 直列のバス：やり取りを装置が始める（_SLV）。
    pub const DEVICE_STARTS: n_device_connection_flags = n_device_connection_flags(1 << 1);
    /// GPIO：割り込みの接続（GpioInt）。無ければ IO の接続（GpioIo）。
    pub const GPIO_INTERRUPT: n_device_connection_flags = n_device_connection_flags(1 << 2);
    /// GpioInt：edge で伝える。無ければ level（_MOD）。
    pub const GPIO_EDGE: n_device_connection_flags = n_device_connection_flags(1 << 3);
    /// GpioInt：系を起こせる（_WKC）。
    pub const GPIO_WAKE: n_device_connection_flags = n_device_connection_flags(1 << 4);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_device_connection_flags = n_device_connection_flags(31);
    pub const fn contains(self, other: n_device_connection_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_device_connection_flags {
    type Output = n_device_connection_flags;
    fn bitor(self, o: n_device_connection_flags) -> n_device_connection_flags {
        n_device_connection_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_device_connection_flags {
    type Output = n_device_connection_flags;
    fn bitand(self, o: n_device_connection_flags) -> n_device_connection_flags {
        n_device_connection_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_device_connection_flags {
    fn bitor_assign(&mut self, o: n_device_connection_flags) {
        self.0 |= o.0;
    }
}
pub const N_DEVICE_CONNECTION_FLAGS_SHARED: n_device_connection_flags = n_device_connection_flags::SHARED;
pub const N_DEVICE_CONNECTION_FLAGS_DEVICE_STARTS: n_device_connection_flags = n_device_connection_flags::DEVICE_STARTS;
pub const N_DEVICE_CONNECTION_FLAGS_GPIO_INTERRUPT: n_device_connection_flags = n_device_connection_flags::GPIO_INTERRUPT;
pub const N_DEVICE_CONNECTION_FLAGS_GPIO_EDGE: n_device_connection_flags = n_device_connection_flags::GPIO_EDGE;
pub const N_DEVICE_CONNECTION_FLAGS_GPIO_WAKE: n_device_connection_flags = n_device_connection_flags::GPIO_WAKE;
/// GpioInt の極性（_POL）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_gpio_polarity(pub u8);
impl n_device_gpio_polarity {
    pub const ACTIVE_HIGH: n_device_gpio_polarity = n_device_gpio_polarity(0);
    pub const ACTIVE_LOW: n_device_gpio_polarity = n_device_gpio_polarity(1);
    pub const ACTIVE_BOTH: n_device_gpio_polarity = n_device_gpio_polarity(2);
}
pub const N_DEVICE_GPIO_POLARITY_ACTIVE_HIGH: n_device_gpio_polarity = n_device_gpio_polarity::ACTIVE_HIGH;
pub const N_DEVICE_GPIO_POLARITY_ACTIVE_LOW: n_device_gpio_polarity = n_device_gpio_polarity::ACTIVE_LOW;
pub const N_DEVICE_GPIO_POLARITY_ACTIVE_BOTH: n_device_gpio_polarity = n_device_gpio_polarity::ACTIVE_BOTH;
/// GpioIo の向きの制限（_IOR）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_gpio_restriction(pub u8);
impl n_device_gpio_restriction {
    /// 入りにも出にも使える。
    pub const ANY: n_device_gpio_restriction = n_device_gpio_restriction(0);
    pub const INPUT: n_device_gpio_restriction = n_device_gpio_restriction(1);
    pub const OUTPUT: n_device_gpio_restriction = n_device_gpio_restriction(2);
    /// 形を明に変えるまで保つ。
    pub const PRESERVE: n_device_gpio_restriction = n_device_gpio_restriction(3);
}
pub const N_DEVICE_GPIO_RESTRICTION_ANY: n_device_gpio_restriction = n_device_gpio_restriction::ANY;
pub const N_DEVICE_GPIO_RESTRICTION_INPUT: n_device_gpio_restriction = n_device_gpio_restriction::INPUT;
pub const N_DEVICE_GPIO_RESTRICTION_OUTPUT: n_device_gpio_restriction = n_device_gpio_restriction::OUTPUT;
pub const N_DEVICE_GPIO_RESTRICTION_PRESERVE: n_device_gpio_restriction = n_device_gpio_restriction::PRESERVE;
/// UART の parity（_PAR）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_device_uart_parity(pub u8);
impl n_device_uart_parity {
    pub const NONE: n_device_uart_parity = n_device_uart_parity(0);
    pub const EVEN: n_device_uart_parity = n_device_uart_parity(1);
    pub const ODD: n_device_uart_parity = n_device_uart_parity(2);
    pub const MARK: n_device_uart_parity = n_device_uart_parity(3);
    pub const SPACE: n_device_uart_parity = n_device_uart_parity(4);
}
pub const N_DEVICE_UART_PARITY_NONE: n_device_uart_parity = n_device_uart_parity::NONE;
pub const N_DEVICE_UART_PARITY_EVEN: n_device_uart_parity = n_device_uart_parity::EVEN;
pub const N_DEVICE_UART_PARITY_ODD: n_device_uart_parity = n_device_uart_parity::ODD;
pub const N_DEVICE_UART_PARITY_MARK: n_device_uart_parity = n_device_uart_parity::MARK;
pub const N_DEVICE_UART_PARITY_SPACE: n_device_uart_parity = n_device_uart_parity::SPACE;
/// GPIO の接続。pin の番号は提供者の中の 0 からの番号で、pin_first から pin_count 個。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_gpio {
    pub polarity: n_device_gpio_polarity,
    /// _PPI の値：0 既定、1 pull up、2 pull down、3 無し。0x80 から 0xff は提供者の作り手が決める値。
    pub pull: u8,
    pub restriction: n_device_gpio_restriction,
    pub reserved: u8,
    /// 出すときの力、百分の一 mA（_DRS）。0 は既定。
    pub drive_strength: u16,
    /// 割り込みの揺れの除き、百分の一 ms（_DBT）。0 は除かない。
    pub debounce: u16,
    pub pin_first: u32,
    pub pin_count: u32,
}
impl Default for n_device_gpio {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_gpio>() == 16);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, polarity) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, pull) == 1);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, restriction) == 2);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, reserved) == 3);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, drive_strength) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, debounce) == 6);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, pin_first) == 8);
const _: () = assert!(core::mem::offset_of!(n_device_gpio, pin_count) == 12);
/// I2C の接続。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_i2c {
    /// 一番速い速さ、Hz（_SPE）。
    pub speed: u32,
    /// _ADR。
    pub address: u16,
    /// 10 bit の番地（_MOD）。
    pub ten_bit: u8,
    pub reserved: u8,
}
impl Default for n_device_i2c {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_i2c>() == 8);
const _: () = assert!(core::mem::offset_of!(n_device_i2c, speed) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_i2c, address) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_i2c, ten_bit) == 6);
const _: () = assert!(core::mem::offset_of!(n_device_i2c, reserved) == 7);
/// SPI の接続。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_spi {
    /// Hz（_SPE）。
    pub speed: u32,
    /// 装置を選ぶ値（_ADR）。
    pub select: u16,
    /// 一番小さい転送の bit の数（_LEN）。
    pub bits: u8,
    /// 3 線（_MOD）。
    pub three_wire: u8,
    /// 選ぶ線は high で選ぶ（_DPL）。
    pub select_high: u8,
    /// 二つ目の相で読む（_PHA）。
    pub phase_second: u8,
    /// 休みの clock は high（_POL）。
    pub clock_high: u8,
    pub reserved: u8,
}
impl Default for n_device_spi {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_spi>() == 12);
const _: () = assert!(core::mem::offset_of!(n_device_spi, speed) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_spi, select) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_spi, bits) == 6);
const _: () = assert!(core::mem::offset_of!(n_device_spi, three_wire) == 7);
const _: () = assert!(core::mem::offset_of!(n_device_spi, select_high) == 8);
const _: () = assert!(core::mem::offset_of!(n_device_spi, phase_second) == 9);
const _: () = assert!(core::mem::offset_of!(n_device_spi, clock_high) == 10);
const _: () = assert!(core::mem::offset_of!(n_device_spi, reserved) == 11);
/// UART の接続。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_uart {
    /// _SPE。
    pub baud: u32,
    /// _RXL。
    pub rx_fifo: u16,
    /// _TXL。
    pub tx_fifo: u16,
    /// 5 から 9（_LEN）。
    pub data_bits: u8,
    /// _STB：0 無し、1 一つ、2 一つ半、3 二つ。
    pub stop_bits: u8,
    pub parity: n_device_uart_parity,
    /// 0 無し、1 線（RTS と CTS）、2 XON と XOFF（_FLC）。
    pub flow: u8,
    /// 使う線（_LIN）：bit 7 RTS、6 CTS、5 DTR、4 DSR、3 RI、2 DTD。
    pub lines: u8,
    /// _END。
    pub big_endian: u8,
    pub reserved: [u8; 2],
}
impl Default for n_device_uart {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_uart>() == 16);
const _: () = assert!(core::mem::offset_of!(n_device_uart, baud) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_uart, rx_fifo) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_uart, tx_fifo) == 6);
const _: () = assert!(core::mem::offset_of!(n_device_uart, data_bits) == 8);
const _: () = assert!(core::mem::offset_of!(n_device_uart, stop_bits) == 9);
const _: () = assert!(core::mem::offset_of!(n_device_uart, parity) == 10);
const _: () = assert!(core::mem::offset_of!(n_device_uart, flow) == 11);
const _: () = assert!(core::mem::offset_of!(n_device_uart, lines) == 12);
const _: () = assert!(core::mem::offset_of!(n_device_uart, big_endian) == 13);
const _: () = assert!(core::mem::offset_of!(n_device_uart, reserved) == 14);
/// CSI-2 の接続。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_csi2 {
    /// 0 は C-PHY、1 は D-PHY。
    pub phy: u8,
    /// 受け手の口。
    pub local_port: u8,
    pub reserved: [u8; 2],
}
impl Default for n_device_csi2 {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_device_csi2>() == 4);
const _: () = assert!(core::mem::offset_of!(n_device_csi2, phy) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_csi2, local_port) == 1);
const _: () = assert!(core::mem::offset_of!(n_device_csi2, reserved) == 2);
#[repr(C)]
#[derive(Copy, Clone)]
pub union n_device_connection_detail {
    pub detail: [u8; 16],
    pub gpio: n_device_gpio,
    pub i2c: n_device_i2c,
    pub spi: n_device_spi,
    pub uart: n_device_uart,
    pub csi2: n_device_csi2,
}
/// 接続：装置がほかの装置（提供者）の GPIO の pin か直列のバスを使う。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_device_connection {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub link: n_device_link,
    /// 同じ link の接続の中の順（_CRS の順）。
    pub slot: u32,
    /// 提供者の装置の id。0 は記述が名指す装置が木に無い。
    pub provider: u32,
    /// 提供者の中の口の番号（Resource Source Index）。
    pub instance: u32,
    pub flags: n_device_connection_flags,
    pub reserved_1: u32,
    pub detail: n_device_connection_detail,
}
impl Default for n_device_connection {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_DEVICE_CONNECTION_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_device_connection>() == 48);
const _: () = assert!(core::mem::offset_of!(n_device_connection, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_device_connection, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_device_connection, link) == 8);
const _: () = assert!(core::mem::offset_of!(n_device_connection, slot) == 12);
const _: () = assert!(core::mem::offset_of!(n_device_connection, provider) == 16);
const _: () = assert!(core::mem::offset_of!(n_device_connection, instance) == 20);
const _: () = assert!(core::mem::offset_of!(n_device_connection, flags) == 24);
const _: () = assert!(core::mem::offset_of!(n_device_connection, reserved_1) == 28);
const _: () = assert!(core::mem::offset_of!(n_device_connection, detail) == 32);
/// 台帳の写し。id の順に並べて持つ。
#[repr(C)]
pub struct n_device_ledger {
    _opaque: [u8; 0],
}
/// 実装が見せる装置の口（装置ごとの道具、利用者の空間の半分の driver）。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_device {
    pub handle: i32,
}
/// 口が知らせた（実装の ddk_interface_signal）。
pub const N_DEVICE_RECEIVABLE: u32 = 1;
/// 要求の入力の byte の数の上限。
pub const N_DEVICE_REQUEST_INPUT_MAX: u64 = 65536;
/// 要求の出力の byte の数の上限。
pub const N_DEVICE_REQUEST_OUTPUT_MAX: u64 = 1048576;
unsafe extern "C" {
    /// 空の写しを作る（世代 0）。device_ledger_update で読む。
    pub fn n_device_ledger_create(result: *mut *mut n_device_ledger) -> n_result;
    /// 写しより新しい台帳の差分を取り込み、受けた記録の数を返す。途中で失敗すれば写しを空にし、次は全部を読み直す。
    pub fn n_device_ledger_update(ledger: *mut n_device_ledger) -> n_result;
    /// 写しの台帳の世代。
    pub fn n_device_ledger_generation(ledger: *mut n_device_ledger) -> u64;
    /// 写しの装置の数。
    pub fn n_device_ledger_count(ledger: *mut n_device_ledger) -> u32;
    /// index 番目（id の順）の装置を record に書く。index が数を越えれば not_found。
    pub fn n_device_ledger_item(ledger: *mut n_device_ledger, index: u32, record: *mut n_device_record) -> n_result;
    /// id の装置の index。写しに無ければ not_found。
    pub fn n_device_ledger_find(ledger: *mut n_device_ledger, id: u32) -> n_result;
    /// index 番目の装置の、鍵 key の最初の数の性質の値。無ければ not_found。
    pub fn n_device_ledger_number(ledger: *mut n_device_ledger, index: u32, key: u32, result: *mut u64) -> n_result;
    /// index 番目の装置の接続を容量まで書き、全部の数を返す。
    pub fn n_device_ledger_connections(ledger: *mut n_device_ledger, index: u32, connections: *mut n_device_connection, connections_capacity: usize, connections_element_bytes: usize) -> n_result;
    /// 写しを放す。
    pub fn n_device_ledger_free(ledger: *mut n_device_ledger);
    /// 台帳の装置 device（id）の口 name を開く。口が能力を求めるなら capability にその能力の handle を一つ渡し、求めないなら
    /// 空にする。装置か口が無ければ not_found、能力が違えば denied。
    pub fn n_device_open(device: u32, name: *const u8, name_bytes: usize, capability: *const n_capability, capability_count: usize, result: *mut n_device) -> n_result;
    /// 口の op に input を渡し、output に容量まで受けて、書いた byte の数を返す。口の答え（0 以上）を answer に書く。失敗は
    /// 口が返す結果コードか、input と output の上限を越えた too_large、口が外された closed。
    pub fn n_device_request(device: n_device, op: u32, input: *const u8, input_count: usize, output: *mut u8, output_capacity: usize, answer: *mut u64) -> n_result;
    /// 口が見せる記憶の区画 region を共有のページにして返す。口が見せなければ unsupported。
    pub fn n_device_map(device: n_device, region: u32, result: *mut n_shared) -> n_result;
}

// ---- dns ----

/// 問う住所の family（A と AAAA）。空は両方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_dns_family(pub u32);
impl n_dns_family {
    /// A。
    pub const IPV4: n_dns_family = n_dns_family(1 << 0);
    /// AAAA。
    pub const IPV6: n_dns_family = n_dns_family(1 << 1);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_dns_family = n_dns_family(3);
    pub const fn contains(self, other: n_dns_family) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_dns_family {
    type Output = n_dns_family;
    fn bitor(self, o: n_dns_family) -> n_dns_family {
        n_dns_family(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_dns_family {
    type Output = n_dns_family;
    fn bitand(self, o: n_dns_family) -> n_dns_family {
        n_dns_family(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_dns_family {
    fn bitor_assign(&mut self, o: n_dns_family) {
        self.0 |= o.0;
    }
}
pub const N_DNS_FAMILY_IPV4: n_dns_family = n_dns_family::IPV4;
pub const N_DNS_FAMILY_IPV6: n_dns_family = n_dns_family::IPV6;
/// 名前引きの答えの状態。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_dns_status(pub u32);
impl n_dns_status {
    pub const OK: n_dns_status = n_dns_status(0);
    /// 名前が無い（RCODE 3）。
    pub const NXDOMAIN: n_dns_status = n_dns_status(1);
    /// 名前はあるが、その family の住所が無い。
    pub const NODATA: n_dns_status = n_dns_status(2);
    pub const SERVFAIL: n_dns_status = n_dns_status(3);
    pub const REFUSED: n_dns_status = n_dns_status(4);
    /// 問いか答えの形の誤り。
    pub const FORMAT: n_dns_status = n_dns_status(5);
    pub const TIMEOUT: n_dns_status = n_dns_status(6);
    /// server に届かない。
    pub const UNREACHABLE: n_dns_status = n_dns_status(7);
    pub const CANCELLED: n_dns_status = n_dns_status(8);
    /// 記憶か資源が足りない。
    pub const RESOURCE: n_dns_status = n_dns_status(9);
}
pub const N_DNS_STATUS_OK: n_dns_status = n_dns_status::OK;
pub const N_DNS_STATUS_NXDOMAIN: n_dns_status = n_dns_status::NXDOMAIN;
pub const N_DNS_STATUS_NODATA: n_dns_status = n_dns_status::NODATA;
pub const N_DNS_STATUS_SERVFAIL: n_dns_status = n_dns_status::SERVFAIL;
pub const N_DNS_STATUS_REFUSED: n_dns_status = n_dns_status::REFUSED;
pub const N_DNS_STATUS_FORMAT: n_dns_status = n_dns_status::FORMAT;
pub const N_DNS_STATUS_TIMEOUT: n_dns_status = n_dns_status::TIMEOUT;
pub const N_DNS_STATUS_UNREACHABLE: n_dns_status = n_dns_status::UNREACHABLE;
pub const N_DNS_STATUS_CANCELLED: n_dns_status = n_dns_status::CANCELLED;
pub const N_DNS_STATUS_RESOURCE: n_dns_status = n_dns_status::RESOURCE;
/// net_resolve の答えの状態。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_dns_result {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub status: n_dns_status,
    /// 答えの残りの秒（一番短いもの）。
    pub ttl: u32,
}
impl Default for n_dns_result {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_DNS_RESULT_FIRST_BYTES: u32 = 16;
const _: () = assert!(core::mem::size_of::<n_dns_result>() == 16);
const _: () = assert!(core::mem::offset_of!(n_dns_result, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_dns_result, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_dns_result, status) == 8);
const _: () = assert!(core::mem::offset_of!(n_dns_result, ttl) == 12);
/// 答えを一通ずつ受ける名前引き（net_connect が使う形）。
#[repr(C)]
pub struct n_dns_lookup {
    _opaque: [u8; 0],
}
/// dns_lookup_take が受けた一通の答え。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_dns_answer {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// この答えが答える family（ipv4 か ipv6 の一つ）。
    pub family: n_dns_family,
    pub status: n_dns_status,
    /// 0 か、問いが失敗したわけの負の結果コード。
    pub result: i32,
    pub ttl: u32,
    /// この問いの最後の答え。
    pub last: u8,
    pub reserved_1: [u8; 3],
    pub reserved_2: u32,
}
impl Default for n_dns_answer {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_DNS_ANSWER_FIRST_BYTES: u32 = 32;
const _: () = assert!(core::mem::size_of::<n_dns_answer>() == 32);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, family) == 8);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, status) == 12);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, result) == 16);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, ttl) == 20);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, last) == 24);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, reserved_1) == 25);
const _: () = assert!(core::mem::offset_of!(n_dns_answer, reserved_2) == 28);
/// adapter の IPv4 の構成の出どころ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_network_link_state(pub u32);
impl n_network_link_state {
    /// 装置が無い。
    pub const ABSENT: n_network_link_state = n_network_link_state(0);
    /// DHCP の答えを待っている。
    pub const SEARCHING: n_network_link_state = n_network_link_state(1);
    /// DHCP の住所がある。
    pub const LEASED: n_network_link_state = n_network_link_state(2);
    /// 固定の住所。
    pub const FIXED: n_network_link_state = n_network_link_state(3);
}
pub const N_NETWORK_LINK_STATE_ABSENT: n_network_link_state = n_network_link_state::ABSENT;
pub const N_NETWORK_LINK_STATE_SEARCHING: n_network_link_state = n_network_link_state::SEARCHING;
pub const N_NETWORK_LINK_STATE_LEASED: n_network_link_state = n_network_link_state::LEASED;
pub const N_NETWORK_LINK_STATE_FIXED: n_network_link_state = n_network_link_state::FIXED;
/// adapter の IPv6 の構成。DHCPv6 を使うかは RA の M と O の旗が決める（RFC 4861 の 4.2、RFC 8415 の 18.2 の前置き）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_network_link6_state(pub u32);
impl n_network_link6_state {
    /// 装置が無いか IPv6 が動いていない。
    pub const ABSENT: n_network_link6_state = n_network_link6_state(0);
    /// RA が DHCPv6 を求めない：住所は網の核が RA から作る。
    pub const SLAAC: n_network_link6_state = n_network_link6_state(1);
    /// DHCPv6 の答えを待っている。
    pub const SEARCHING: n_network_link6_state = n_network_link6_state(2);
    /// DHCPv6 から住所のほかの構成（DNS の server など）を得た（RFC 8415 の 18.2.6）。
    pub const STATELESS: n_network_link6_state = n_network_link6_state(3);
    /// DHCPv6 の住所がある（IA_NA）。
    pub const LEASED: n_network_link6_state = n_network_link6_state(4);
    /// 固定の IPv6 の住所。
    pub const FIXED: n_network_link6_state = n_network_link6_state(5);
}
pub const N_NETWORK_LINK6_STATE_ABSENT: n_network_link6_state = n_network_link6_state::ABSENT;
pub const N_NETWORK_LINK6_STATE_SLAAC: n_network_link6_state = n_network_link6_state::SLAAC;
pub const N_NETWORK_LINK6_STATE_SEARCHING: n_network_link6_state = n_network_link6_state::SEARCHING;
pub const N_NETWORK_LINK6_STATE_STATELESS: n_network_link6_state = n_network_link6_state::STATELESS;
pub const N_NETWORK_LINK6_STATE_LEASED: n_network_link6_state = n_network_link6_state::LEASED;
pub const N_NETWORK_LINK6_STATE_FIXED: n_network_link6_state = n_network_link6_state::FIXED;
/// サービス network が持つ adapter ごとの DHCP の構成の写し。
#[repr(C)]
pub struct n_network_links {
    _opaque: [u8; 0],
}
/// 一つの adapter の DHCP の構成の今。住所、経路、DNS の server はカーネルの表（net_addresses、net_routes、
/// net_dns_servers）にある。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_network_link {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub adapter: u32,
    pub state: n_network_link_state,
    /// leased：借りた住所の残りの秒。期限なしは 0xffffffff。
    pub lease_seconds: u32,
    pub state6: n_network_link6_state,
    /// IPv6 の leased：借りた住所の有効期間のうち一番短いものの残りの秒。期限なしは 0xffffffff。
    pub lease6_seconds: u32,
    pub reserved_1: u32,
    /// NTP の server：DHCPv4 の option 42（RFC 2132 の 8.3）と DHCPv6 の OPTION_NTP_SERVER（RFC 5908 の 4）。写しの中を
    /// 指し、写しを放すまで読める。
    pub ntp: *const n_net_ip,
    pub ntp_count: u64,
}
impl Default for n_network_link {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NETWORK_LINK_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_network_link>() == 48);
const _: () = assert!(core::mem::offset_of!(n_network_link, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_network_link, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_network_link, adapter) == 8);
const _: () = assert!(core::mem::offset_of!(n_network_link, state) == 12);
const _: () = assert!(core::mem::offset_of!(n_network_link, lease_seconds) == 16);
const _: () = assert!(core::mem::offset_of!(n_network_link, state6) == 20);
const _: () = assert!(core::mem::offset_of!(n_network_link, lease6_seconds) == 24);
const _: () = assert!(core::mem::offset_of!(n_network_link, reserved_1) == 28);
const _: () = assert!(core::mem::offset_of!(n_network_link, ntp) == 32);
unsafe extern "C" {
    /// 名前 name の住所を問い、A と AAAA の両方の答えを待って、net_sort_destinations の順で addresses に容量まで書き、全部の数を
    /// 返す。families が空なら両方、resolver が無ければ機械の resolver に聞く。result に答えの状態を書く。名前が無ければ
    /// not_found。
    pub fn n_net_resolve(name: *const u8, name_bytes: usize, families: n_dns_family, resolver: *const n_net_endpoint, until: u64, cancel: *const n_handle, cancel_count: usize, addresses: *mut n_net_ip, addresses_capacity: usize, result: *mut n_dns_result) -> n_result;
    /// name を問い始める。families と resolver は net_resolve と同じ。答えは family ごとに一通ずつ、着いた順に来る。住所の文字と
    /// localhost の答えも、同じ形で一通来る。
    pub fn n_dns_lookup_start(name: *const u8, name_bytes: usize, families: n_dns_family, resolver: *const n_net_endpoint, result: *mut *mut n_dns_lookup) -> n_result;
    /// 答えを待つ channel（receivable か closed を待つ）。閉じない：lookup が持つ。
    pub fn n_dns_lookup_channel(lookup: *mut n_dns_lookup) -> n_channel;
    /// 来ている答えを一通受け、その住所を addresses に、状態を answer に書いて、住所の数を返す。数が容量より多ければ、何も
    /// 書かず答えを受けずに残して、その数を返す（大きな場所で呼び直す）。答えが無ければ not_ready、サービスが去れば closed。
    pub fn n_dns_lookup_take(lookup: *mut n_dns_lookup, addresses: *mut n_net_ip, addresses_capacity: usize, answer: *mut n_dns_answer) -> n_result;
    /// 名前引きを閉じる。受けていない答えがあってもよい（サービスはそれ以上調べない）。
    pub fn n_dns_lookup_free(lookup: *mut n_dns_lookup);
    /// host への HTTP の接続が通る proxy（設定 network.proxy-host と network.proxy-port）。proxy の名前を proxy に容量まで書き、
    /// 全部の byte の数を返し、port を port に書く。proxy を通らなければ（設定が無いか、host がこの機械の中）0。
    pub fn n_net_proxy_for(host: *const u8, host_bytes: usize, proxy: *mut u8, proxy_capacity: usize, port: *mut u16) -> n_result;
    /// サービス network から adapter ごとの DHCP の構成を読む。答えを until まで待つ。
    pub fn n_network_links_read(until: u64, result: *mut *mut n_network_links) -> n_result;
    /// 写しの adapter の数。
    pub fn n_network_links_count(links: *mut n_network_links) -> u32;
    /// index 番目の adapter の構成を link に書く。index が数を越えれば not_found。
    pub fn n_network_links_item(links: *mut n_network_links, index: u32, link: *mut n_network_link) -> n_result;
    /// 写しを放す。
    pub fn n_network_links_free(links: *mut n_network_links);
}

// ---- document ----

/// 文書の開き方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_document_access(pub u32);
impl n_document_access {
    /// ある文書を読む。
    pub const READ: n_document_access = n_document_access(1);
    /// ある文書を読み書きする。
    pub const EDIT: n_document_access = n_document_access(2);
    /// 新しい空の文書。名前が使われていれば exists。
    pub const CREATE: n_document_access = n_document_access(3);
    /// 新しい中身。保存（か handle_close）で全部を一度に入れ替える。
    pub const REPLACE: n_document_access = n_document_access(4);
}
pub const N_DOCUMENT_ACCESS_READ: n_document_access = n_document_access::READ;
pub const N_DOCUMENT_ACCESS_EDIT: n_document_access = n_document_access::EDIT;
pub const N_DOCUMENT_ACCESS_CREATE: n_document_access = n_document_access::CREATE;
pub const N_DOCUMENT_ACCESS_REPLACE: n_document_access = n_document_access::REPLACE;
/// 文書の byte の錠の種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_document_claim_kind(pub u32);
impl n_document_claim_kind {
    pub const SHARED: n_document_claim_kind = n_document_claim_kind(1);
    pub const EXCLUSIVE: n_document_claim_kind = n_document_claim_kind(2);
}
pub const N_DOCUMENT_CLAIM_KIND_SHARED: n_document_claim_kind = n_document_claim_kind::SHARED;
pub const N_DOCUMENT_CLAIM_KIND_EXCLUSIVE: n_document_claim_kind = n_document_claim_kind::EXCLUSIVE;
/// document_claim の length：offset から文書の終わりの先まで全部。
pub const N_DOCUMENT_WHOLE: u64 = (-1i64) as u64;
/// 保存の仕方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_document_commit_kind(pub u32);
impl n_document_commit_kind {
    /// 媒体に載るまで待つ。
    pub const WAIT: n_document_commit_kind = n_document_commit_kind(1);
    /// すぐ戻る。結果は文書のハンドルの saved で知らせる。
    pub const START: n_document_commit_kind = n_document_commit_kind(2);
    /// 最後に始めた保存の結果（まだなら not_ready）。
    pub const RESULT: n_document_commit_kind = n_document_commit_kind(3);
}
pub const N_DOCUMENT_COMMIT_KIND_WAIT: n_document_commit_kind = n_document_commit_kind::WAIT;
pub const N_DOCUMENT_COMMIT_KIND_START: n_document_commit_kind = n_document_commit_kind::START;
pub const N_DOCUMENT_COMMIT_KIND_RESULT: n_document_commit_kind = n_document_commit_kind::RESULT;
/// 項の見張りが見るもの。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_entry_watch_kind(pub u32);
impl n_entry_watch_kind {
    /// パスの最後の名前を、そのフォルダーの中で（項があってもなくても）。
    pub const NAME: n_entry_watch_kind = n_entry_watch_kind(1);
    /// パスのフォルダーの直下の全部の項（その中のフォルダーの中は見ない）。
    pub const FOLDER: n_entry_watch_kind = n_entry_watch_kind(2);
}
pub const N_ENTRY_WATCH_KIND_NAME: n_entry_watch_kind = n_entry_watch_kind::NAME;
pub const N_ENTRY_WATCH_KIND_FOLDER: n_entry_watch_kind = n_entry_watch_kind::FOLDER;
/// C: が読むだけのわけ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_store_reason(pub u32);
impl n_store_reason {
    /// 書ける。
    pub const NONE: n_store_reason = n_store_reason(0);
    /// 媒体が書き込みを断る：C: は読むだけで開いた。
    pub const MEDIUM: n_store_reason = n_store_reason(1);
    /// C: を開いた後に、媒体が書き込みを断るようになった。
    pub const MEDIUM_LATER: n_store_reason = n_store_reason(2);
    /// C: を開いた後に、媒体が C: より小さくなった。
    pub const SMALLER: n_store_reason = n_store_reason(3);
    /// 保存の用意ができなかった。
    pub const PREPARE: n_store_reason = n_store_reason(4);
    /// 保存を媒体へ書けなかった。
    pub const WRITE: n_store_reason = n_store_reason(5);
    /// 変更を最後まで終えられなかった。
    pub const UNFINISHED: n_store_reason = n_store_reason(6);
    /// 格納庫が自分の規則の破れを見つけた：C: の中身の確認が要る。
    pub const RULE: n_store_reason = n_store_reason(7);
}
pub const N_STORE_REASON_NONE: n_store_reason = n_store_reason::NONE;
pub const N_STORE_REASON_MEDIUM: n_store_reason = n_store_reason::MEDIUM;
pub const N_STORE_REASON_MEDIUM_LATER: n_store_reason = n_store_reason::MEDIUM_LATER;
pub const N_STORE_REASON_SMALLER: n_store_reason = n_store_reason::SMALLER;
pub const N_STORE_REASON_PREPARE: n_store_reason = n_store_reason::PREPARE;
pub const N_STORE_REASON_WRITE: n_store_reason = n_store_reason::WRITE;
pub const N_STORE_REASON_UNFINISHED: n_store_reason = n_store_reason::UNFINISHED;
pub const N_STORE_REASON_RULE: n_store_reason = n_store_reason::RULE;
/// フォルダーの項か開いた文書の記録。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_entry {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 名前（残りは 0）。
    pub name: [u8; 256],
    /// document か folder。
    pub kind: n_kind,
    /// modified の秒の中の ns。
    pub modified_ns: u32,
    pub size: u64,
    /// 変えた時刻（壁時計の秒）。
    pub modified: i64,
    pub id: u64,
    /// 名前の所有者の利用者（0 はシステム）。
    pub owner: u32,
    pub reserved_1: u32,
}
impl Default for n_entry {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_ENTRY_FIRST_BYTES: u32 = 304;
const _: () = assert!(core::mem::size_of::<n_entry>() == 304);
const _: () = assert!(core::mem::offset_of!(n_entry, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_entry, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_entry, name) == 8);
const _: () = assert!(core::mem::offset_of!(n_entry, kind) == 264);
const _: () = assert!(core::mem::offset_of!(n_entry, modified_ns) == 268);
const _: () = assert!(core::mem::offset_of!(n_entry, size) == 272);
const _: () = assert!(core::mem::offset_of!(n_entry, modified) == 280);
const _: () = assert!(core::mem::offset_of!(n_entry, id) == 288);
const _: () = assert!(core::mem::offset_of!(n_entry, owner) == 296);
const _: () = assert!(core::mem::offset_of!(n_entry, reserved_1) == 300);
/// C: の大きさと空き。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_store_usage {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// C: の全体。
    pub total: u64,
    /// 今の版の項が使う byte。
    pub used: u64,
    /// 新しい中身が取れる byte：使われていない所から、保存を待つ変更が持つ所と、C: が自分の保存のために残す所を除く。
    pub available: u64,
    /// 割り当ての単位。
    pub block: u32,
    pub reason: n_store_reason,
    /// reason が失敗によるなら、その失敗の結果コード（負）。ほかは 0。
    pub error: i64,
}
impl Default for n_store_usage {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_STORE_USAGE_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_store_usage>() == 48);
const _: () = assert!(core::mem::offset_of!(n_store_usage, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_store_usage, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_store_usage, total) == 8);
const _: () = assert!(core::mem::offset_of!(n_store_usage, used) == 16);
const _: () = assert!(core::mem::offset_of!(n_store_usage, available) == 24);
const _: () = assert!(core::mem::offset_of!(n_store_usage, block) == 32);
const _: () = assert!(core::mem::offset_of!(n_store_usage, reason) == 36);
const _: () = assert!(core::mem::offset_of!(n_store_usage, error) == 40);
unsafe extern "C" {
    /// パスの文書を開く。
    pub fn n_document_open(path: *const u8, path_bytes: usize, access: n_document_access, result: *mut n_document) -> n_result;
    /// offset から data へ読み、読んだ byte の数を返す（終わりでは 0）。
    pub fn n_document_read_at(document: n_document, offset: u64, data: *mut u8, data_capacity: usize) -> n_result;
    /// offset へ data を書き、書いた byte の数を返す。
    pub fn n_document_write_at(document: n_document, offset: u64, data: *const u8, data_count: usize) -> n_result;
    /// このハンドルが読む大きさ。
    pub fn n_document_size(document: n_document, result: *mut u64) -> n_result;
    /// 開いた文書の記録（名前は空で、大きさはこのハンドルが読む大きさ）。
    pub fn n_document_info(document: n_document, entry: *mut n_entry) -> n_result;
    /// 大きさを変える。増えた byte は 0 と読む。
    pub fn n_document_set_size(document: n_document, size: u64) -> n_result;
    /// ハンドルの次の保存が自分の時刻の代わりに記録する変えた時刻（壁時計の ns。1970 より前でない）。後の書き込みか大きさの
    /// 変更で取り消される。読むハンドルは denied。
    pub fn n_document_set_modified(document: n_document, wall_ns: i64) -> n_result;
    /// byte [offset, offset + length)（document_whole は終わりまで）の錠を取る。wait が偽なら待たず、取れなければ not_ready。
    /// wait が真なら取れるまで止まる。
    pub fn n_document_claim(document: n_document, offset: u64, length: u64, how: n_document_claim_kind, wait: u8) -> n_result;
    /// その範囲そのものの錠を解く。
    pub fn n_document_release(document: n_document, offset: u64, length: u64) -> n_result;
    /// 同じ文書の edit のハンドルが、どのアプリでも共有する記憶の番号 region（bytes、初めは 0）：shared_map でマップする書ける
    /// 共有のページ。無ければ create が真の時に作る（偽なら not_found）。ある region と違う大きさは invalid。記憶は文書の最後の
    /// ハンドルが閉じるまで続く。edit でないハンドルは denied。
    pub fn n_document_memory(document: n_document, region: u32, bytes: usize, create: u8, result: *mut n_shared) -> n_result;
    /// 読むハンドルが読むものの [offset, offset + bytes) を、shared_map で read でマップする共有のページにする：頁は初めて触れた時に
    /// 文書から読み、終わりの先は 0 と読む。offset は頁の倍数。変わりうるハンドルは denied。
    pub fn n_document_map(document: n_document, offset: u64, bytes: usize, result: *mut n_shared) -> n_result;
    /// 保存する（how のとおり）。
    pub fn n_document_commit(document: n_document, how: n_document_commit_kind) -> n_result;
    /// パスの文書の全部を data で一度に置き換える。
    pub fn n_document_save(path: *const u8, path_bytes: usize, data: *const u8, data_count: usize) -> n_result;
    /// パスの文書の後ろに data を足す。
    pub fn n_document_append(path: *const u8, path_bytes: usize, data: *const u8, data_count: usize) -> n_result;
    /// パスの文書の全部を data の容量まで読み、文書の大きさを返す。
    pub fn n_document_load(path: *const u8, path_bytes: usize, data: *mut u8, data_capacity: usize) -> n_result;
    /// パスの項の記録。
    pub fn n_entry_info(path: *const u8, path_bytes: usize, entry: *mut n_entry) -> n_result;
    /// C: の大きさと空き。
    pub fn n_store_space(usage: *mut n_store_usage) -> n_result;
    /// パスの項を消す。開いたハンドルは消した文書を読み続ける。
    pub fn n_entry_remove(path: *const u8, path_bytes: usize) -> n_result;
    /// パスのフォルダーか文書が今から持つ変えた時刻（壁時計の ns。1970 より前でない）：フォルダーは中のものが変わるまで、
    /// 文書は次の保存が自分の時刻を記録するまで。呼ぶ側が消せない項は denied。
    pub fn n_entry_set_modified(path: *const u8, path_bytes: usize, wall_ns: i64) -> n_result;
    /// 項の名前を変える。to が使われていれば exists（置き換えない）。
    pub fn n_entry_move(from: *const u8, from_bytes: usize, to: *const u8, to_bytes: usize) -> n_result;
    /// entry_move と同じだが、文書 from が文書 to の名前を取れる。to の文書は同じ保存で消える（entry_remove と同じく、開いた
    /// ハンドルは持ち続ける）。ほかの項が to にあれば exists。
    pub fn n_entry_replace(from: *const u8, from_bytes: usize, to: *const u8, to_bytes: usize) -> n_result;
    /// C: の見張り（watch_take）。変化は、新しく開く、entry_info、folder_list のどれかに見えた時に数える：項の作り、消し、
    /// 出入り、名前の変更（大文字と小文字も）、置き換え、文書の書いた中身の取り込み。見るフォルダーは中身で持つ：動いても
    /// 見続け、消えると見張りは closed になる。呼ぶ側に見えない項は数えない。フォルダーが無ければ not_found。
    pub fn n_entry_watch(path: *const u8, path_bytes: usize, what: n_entry_watch_kind, result: *mut n_watch) -> n_result;
    /// パスのフォルダーを作る。
    pub fn n_folder_create(path: *const u8, path_bytes: usize) -> n_result;
    /// パスのフォルダーの、start 番目からの項を entries の容量まで書き、start から後の項の全部の数を返す。
    pub fn n_folder_list(path: *const u8, path_bytes: usize, entries: *mut n_entry, entries_capacity: usize, entries_element_bytes: usize, start: u64) -> n_result;
}

// ---- events ----

/// events_unwatch の答え。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_events_unwatched(pub u32);
impl n_events_unwatched {
    /// その token の見張りは無い。
    pub const UNKNOWN: n_events_unwatched = n_events_unwatched(0);
    /// 外した。
    pub const REMOVED: n_events_unwatched = n_events_unwatched(1);
    /// もう知らせた（番地とタイマーの一度きりの見張り）。
    pub const NOTIFIED: n_events_unwatched = n_events_unwatched(2);
}
pub const N_EVENTS_UNWATCHED_UNKNOWN: n_events_unwatched = n_events_unwatched::UNKNOWN;
pub const N_EVENTS_UNWATCHED_REMOVED: n_events_unwatched = n_events_unwatched::REMOVED;
pub const N_EVENTS_UNWATCHED_NOTIFIED: n_events_unwatched = n_events_unwatched::NOTIFIED;
unsafe extern "C" {
    /// イベントキューを作る。
    pub fn n_events_create(result: *mut n_events) -> n_result;
    /// handle の interest の出来事を、token で知らせるよう見張る。同じ token の見張りは置き換わる。
    pub fn n_events_watch(events: n_events, handle: n_handle, interest: n_event, token: u64) -> n_result;
    /// 番地 address の 4 byte の語が expected でなくなるか、その番地に wake_address があれば、一度だけ address を token で
    /// 知らせる。
    pub fn n_events_watch_address(events: n_events, address: usize, expected: u32, token: u64) -> n_result;
    /// 単調時計の due に、その後は period ns の格子の上で毎回（0 は一度だけ）、timer を token で知らせる。
    pub fn n_events_timer(events: n_events, due: u64, period: u64, token: u64) -> n_result;
    /// token の見張りを外す。
    pub fn n_events_unwatch(events: n_events, token: u64) -> n_result;
    /// until まで待ち、用意のできた見張りを notifications に書き、書いた数を返す。締め切りまでに一つも無ければ timeout
    /// （until が過ぎていれば待たずに見る）。
    pub fn n_events_wait(events: n_events, notifications: *mut n_notification, notifications_capacity: usize, until: u64) -> n_result;
    /// 見張りが前の取り出しの後に受けた変化の数を取り出す（0 は無し）。見張るものが無くなると、残りを渡した後に closed。
    pub fn n_watch_take(watch: n_watch) -> n_result;
}

// ---- gpu ----

/// GPU の仕事の進みを表す 64 bit の値。値は GPU が書くシステムメモリーの語で、減らない。channel でほかのプロセスへ渡せ、
/// 渡した先でも同じ値を待てる。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_gpu_fence {
    pub handle: i32,
}
/// fence の値一つ。イベントキューで見張る：値が届くと receivable が立ち、fence が失敗すると closed も立つ。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_gpu_point {
    pub handle: i32,
}
pub const N_GPU_POINT_RECEIVABLE: u32 = 1;
pub const N_GPU_POINT_CLOSED: u32 = 4;
/// GPU のドライバーが持つ GPU のメモリーの画像一枚。handle を持つプログラムは、その画像を同じ GPU のドライバーに
/// 開かせてよい（handle が権利）。channel でほかのプロセスへ渡せる。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_gpu_buffer {
    pub handle: i32,
}
/// GPU の性質。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_gpu_flags(pub u32);
impl n_gpu_flags {
    /// ディスプレイの出力を持つ（台帳の同じ装置が画面を出している）。
    pub const DISPLAY: n_gpu_flags = n_gpu_flags(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_gpu_flags = n_gpu_flags(1);
    pub const fn contains(self, other: n_gpu_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_gpu_flags {
    type Output = n_gpu_flags;
    fn bitor(self, o: n_gpu_flags) -> n_gpu_flags {
        n_gpu_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_gpu_flags {
    type Output = n_gpu_flags;
    fn bitand(self, o: n_gpu_flags) -> n_gpu_flags {
        n_gpu_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_gpu_flags {
    fn bitor_assign(&mut self, o: n_gpu_flags) {
        self.0 |= o.0;
    }
}
pub const N_GPU_FLAGS_DISPLAY: n_gpu_flags = n_gpu_flags::DISPLAY;
/// 機械の GPU 一つ。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_gpu_info {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 台帳の装置の id。
    pub device: u32,
    /// PCI の ID。
    pub vendor: u16,
    pub device_id: u16,
    pub subsystem_vendor: u16,
    pub subsystem_id: u16,
    pub flags: n_gpu_flags,
    /// 近い NUMA ノード（-1：分からない）。
    pub node: i32,
    pub reserved_1: u32,
    /// 台帳の装置の名前。残りは 0。
    pub name: [u8; 64],
    /// Vulkan のドライバーの実装の鍵（拡張ポイント nocturne.vulkan.driver の実装を選ぶ語）。残りは 0。
    pub driver: [u8; 64],
}
impl Default for n_gpu_info {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_GPU_INFO_FIRST_BYTES: u32 = 160;
const _: () = assert!(core::mem::size_of::<n_gpu_info>() == 160);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, device) == 8);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, vendor) == 12);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, device_id) == 14);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, subsystem_vendor) == 16);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, subsystem_id) == 18);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, flags) == 20);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, node) == 24);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, reserved_1) == 28);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, name) == 32);
const _: () = assert!(core::mem::offset_of!(n_gpu_info, driver) == 96);
/// 画素の形式。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_gpu_pixel_format(pub u32);
impl n_gpu_pixel_format {
    pub const NONE: n_gpu_pixel_format = n_gpu_pixel_format(0);
    pub const XRGB8888: n_gpu_pixel_format = n_gpu_pixel_format(1);
    pub const ARGB8888: n_gpu_pixel_format = n_gpu_pixel_format(2);
    pub const XBGR8888: n_gpu_pixel_format = n_gpu_pixel_format(3);
    pub const ABGR8888: n_gpu_pixel_format = n_gpu_pixel_format(4);
    pub const XRGB2101010: n_gpu_pixel_format = n_gpu_pixel_format(5);
    pub const ARGB2101010: n_gpu_pixel_format = n_gpu_pixel_format(6);
    pub const XBGR2101010: n_gpu_pixel_format = n_gpu_pixel_format(7);
    pub const ABGR2101010: n_gpu_pixel_format = n_gpu_pixel_format(8);
    pub const RGBA16F: n_gpu_pixel_format = n_gpu_pixel_format(9);
}
pub const N_GPU_PIXEL_FORMAT_NONE: n_gpu_pixel_format = n_gpu_pixel_format::NONE;
pub const N_GPU_PIXEL_FORMAT_XRGB8888: n_gpu_pixel_format = n_gpu_pixel_format::XRGB8888;
pub const N_GPU_PIXEL_FORMAT_ARGB8888: n_gpu_pixel_format = n_gpu_pixel_format::ARGB8888;
pub const N_GPU_PIXEL_FORMAT_XBGR8888: n_gpu_pixel_format = n_gpu_pixel_format::XBGR8888;
pub const N_GPU_PIXEL_FORMAT_ABGR8888: n_gpu_pixel_format = n_gpu_pixel_format::ABGR8888;
pub const N_GPU_PIXEL_FORMAT_XRGB2101010: n_gpu_pixel_format = n_gpu_pixel_format::XRGB2101010;
pub const N_GPU_PIXEL_FORMAT_ARGB2101010: n_gpu_pixel_format = n_gpu_pixel_format::ARGB2101010;
pub const N_GPU_PIXEL_FORMAT_XBGR2101010: n_gpu_pixel_format = n_gpu_pixel_format::XBGR2101010;
pub const N_GPU_PIXEL_FORMAT_ABGR2101010: n_gpu_pixel_format = n_gpu_pixel_format::ABGR2101010;
pub const N_GPU_PIXEL_FORMAT_RGBA16F: n_gpu_pixel_format = n_gpu_pixel_format::RGBA16F;
/// layout の線形の画像：行 y が記憶の頭から y × pitch byte に始まる width 画素の format の並び。
pub const N_GPU_LAYOUT_LINEAR: u64 = 0;
/// buffer の値。画像でないメモリーは width、height、format、pitch が 0。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_gpu_buffer_value {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 台帳の装置の id。
    pub device: u32,
    /// 画素。
    pub width: u32,
    pub height: u32,
    pub format: n_gpu_pixel_format,
    /// 行の間の byte。線形でない layout ではドライバーの値（0 でよい）。
    pub pitch: u32,
    pub reserved_1: u32,
    /// 記憶の byte。0 でない。
    pub size: u64,
    /// gpu_layout_linear か、その GPU のドライバーが決める配置（tile の並び、圧縮）の値。
    pub layout: u64,
}
impl Default for n_gpu_buffer_value {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_GPU_BUFFER_VALUE_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_gpu_buffer_value>() == 48);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, device) == 8);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, width) == 12);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, height) == 16);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, format) == 20);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, pitch) == 24);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, reserved_1) == 28);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, size) == 32);
const _: () = assert!(core::mem::offset_of!(n_gpu_buffer_value, layout) == 40);
unsafe extern "C" {
    /// 台帳が出す GPU のうち、Vulkan のドライバーの実装が受け持ったものを gpus に書き、全部の数を返す。実装は初めて要る時に
    /// 読み込み、一つの実装をプロセスに一度だけ読み込む。実装が契約を満たさないか受け持たなかった GPU は外し、二度と試さない。
    /// ただし実装がまだ無い時、記憶が足りない時、GPU のドライバーがまだ客を受けていない時は、次の一覧で聞き直す。呼ぶたびに
    /// 台帳を読み直すので、後から来た GPU は後の一覧に入る。
    /// ドライバーの実装の読み込み（init を走らせる）と、その関数の呼び出しを含むので、深さを決めない。
    pub fn n_gpu_list(gpus: *mut n_gpu_info, gpus_capacity: usize, gpus_element_bytes: usize) -> n_result;
    /// 台帳の装置 device の GPU の fence を作る。値は共有メモリー memory の offset（8 byte に揃う）の 64 bit の語。GPU が無ければ
    /// not_found、memory が RAM でなければ wrong_kind、位置が揃わないかメモリーの外なら invalid。
    pub fn n_gpu_fence_create(device: u32, memory: n_shared, offset: u64, result: *mut n_gpu_fence) -> n_result;
    /// gpu_fence_create と同じで、共有メモリー failure_memory の failure_offset の 64 bit の語を失敗の語にする：その語が 0 でなく
    /// なると fence は失敗し、値はもう進まない。
    pub fn n_gpu_fence_create_with_failure(device: u32, memory: n_shared, offset: u64, failure_memory: n_shared, failure_offset: u64, result: *mut n_gpu_fence) -> n_result;
    /// fence の値が value 以上になるまで until まで待つ。fence が失敗したか GPU が失われれば closed、プログラムが止められれば
    /// stopped。
    pub fn n_gpu_fence_wait(fence: n_gpu_fence, value: u64, until: u64) -> n_result;
    /// fence の値 value の一点を作る。複数の fence やほかの物と一緒に待つ時に使う。一点だけを待つなら gpu_fence_wait。
    pub fn n_gpu_fence_point(fence: n_gpu_fence, value: u64, result: *mut n_gpu_point) -> n_result;
    /// buffer の値を value に書く。GPU が失われていれば closed。
    pub fn n_gpu_buffer_info(buffer: n_gpu_buffer, value: *mut n_gpu_buffer_value) -> n_result;
    /// 窓 window（UI のライブラリーの窓の番号）へ出す VkSurfaceKHR を作り、その値を返す。instance は VkInstance の番地。窓は
    /// プログラムのもののままで、surface より後に閉じる。放すのは vkDestroySurfaceKHR。窓の大きさが変わると、その surface の
    /// swapchain は VK_ERROR_OUT_OF_DATE_KHR を返すので、作り直す。window が窓の番号の範囲に無ければ invalid。
    pub fn n_vulkan_surface_create(instance: usize, window: u32) -> n_result;
}

// ---- image ----

/// イメージの印。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_image_flags(pub u32);
impl n_image_flags {
    /// エントリーイメージ（nocturne.abi を提供する）。
    pub const ENTRY: n_image_flags = n_image_flags(1 << 0);
    /// プロセスのプログラムのイメージ。
    pub const PROGRAM: n_image_flags = n_image_flags(1 << 1);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_image_flags = n_image_flags(3);
    pub const fn contains(self, other: n_image_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_image_flags {
    type Output = n_image_flags;
    fn bitor(self, o: n_image_flags) -> n_image_flags {
        n_image_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_image_flags {
    type Output = n_image_flags;
    fn bitand(self, o: n_image_flags) -> n_image_flags {
        n_image_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_image_flags {
    fn bitor_assign(&mut self, o: n_image_flags) {
        self.0 |= o.0;
    }
}
pub const N_IMAGE_FLAGS_ENTRY: n_image_flags = n_image_flags::ENTRY;
pub const N_IMAGE_FLAGS_PROGRAM: n_image_flags = n_image_flags::PROGRAM;
/// プロセスの中のイメージの、コードが読む部分。番地は全部マップした先の番地。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_image {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// イメージのオフセット 0 がマップされた番地。
    pub base: usize,
    /// イメージは [base, base + span) にある。
    pub span: usize,
    /// エントリーポイント（プログラム、ドライバー、プロセスのランタイム）。ほかは 0。
    pub entry: usize,
    /// 8 byte の関数の番地の並び。前から呼ぶ。
    pub init: n_range,
    /// 後ろから呼ぶ。
    pub fini: n_range,
    /// TLS のテンプレート（初めの値の部分）。
    pub tls: n_range,
    /// TLS のブロックの全体。テンプレートの後ろは 0。0 は TLS なし。
    pub tls_bytes: u64,
    pub tls_align: u64,
    /// 巻き戻しの索引（docs/nos.md の struct nos_unwind の並び）。
    pub unwind_index: n_range,
    /// CFI の CIE と FDE。
    pub unwind: n_range,
    /// 静的な TLS（起動の集合）：TLS のブロックの、スレッドポインターからの差（0 以下）。ほかは 0。
    pub tls_offset: i64,
    /// 動的な TLS（起動の後に読み込んだイメージ）：プロセスの中の番号。ほかは 0。
    pub tls_number: u32,
    pub flags: n_image_flags,
}
impl Default for n_image {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_IMAGE_FIRST_BYTES: u32 = 144;
const _: () = assert!(core::mem::size_of::<n_image>() == 144);
const _: () = assert!(core::mem::offset_of!(n_image, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_image, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_image, base) == 8);
const _: () = assert!(core::mem::offset_of!(n_image, span) == 16);
const _: () = assert!(core::mem::offset_of!(n_image, entry) == 24);
const _: () = assert!(core::mem::offset_of!(n_image, init) == 32);
const _: () = assert!(core::mem::offset_of!(n_image, fini) == 48);
const _: () = assert!(core::mem::offset_of!(n_image, tls) == 64);
const _: () = assert!(core::mem::offset_of!(n_image, tls_bytes) == 80);
const _: () = assert!(core::mem::offset_of!(n_image, tls_align) == 88);
const _: () = assert!(core::mem::offset_of!(n_image, unwind_index) == 96);
const _: () = assert!(core::mem::offset_of!(n_image, unwind) == 112);
const _: () = assert!(core::mem::offset_of!(n_image, tls_offset) == 128);
const _: () = assert!(core::mem::offset_of!(n_image, tls_number) == 136);
const _: () = assert!(core::mem::offset_of!(n_image, flags) == 140);
/// 結び付けの失敗のわけ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_link_reason(pub u32);
impl n_link_reason {
    /// 要求を満たすプロバイダーが無い。
    pub const PROVIDER: n_link_reason = n_link_reason(1);
    /// 提供者の minor が要求に足りない。
    pub const VERSION: n_link_reason = n_link_reason(2);
    /// 強いインポートのエクスポートが無いか、その since が要求の minor より新しい。
    pub const SYMBOL: n_link_reason = n_link_reason(3);
    /// プロバイダーの依存に輪がある。
    pub const CYCLE: n_link_reason = n_link_reason(4);
    /// SINGLE のイメージを文書で名指したか、SINGLE の組の表の項が食い違う。
    pub const SINGLE: n_link_reason = n_link_reason(5);
    /// 置き換えの項が置き換えられるエクスポートを指さない。
    pub const REPLACEMENT: n_link_reason = n_link_reason(6);
    /// nocturne.abi を要求できないイメージが要求した。
    pub const ABI: n_link_reason = n_link_reason(7);
    /// 文書の種類が読み込みに合わないか、イメージが壊れている。
    pub const KIND: n_link_reason = n_link_reason(8);
    /// プログラムが提供する名前と major を、ほかのイメージも提供する。
    pub const CONFLICT: n_link_reason = n_link_reason(9);
    /// 起動の集合にプロセスのランタイムがちょうど一つないか、二つ目を読み込んだ。
    pub const RUNTIME: n_link_reason = n_link_reason(10);
}
pub const N_LINK_REASON_PROVIDER: n_link_reason = n_link_reason::PROVIDER;
pub const N_LINK_REASON_VERSION: n_link_reason = n_link_reason::VERSION;
pub const N_LINK_REASON_SYMBOL: n_link_reason = n_link_reason::SYMBOL;
pub const N_LINK_REASON_CYCLE: n_link_reason = n_link_reason::CYCLE;
pub const N_LINK_REASON_SINGLE: n_link_reason = n_link_reason::SINGLE;
pub const N_LINK_REASON_REPLACEMENT: n_link_reason = n_link_reason::REPLACEMENT;
pub const N_LINK_REASON_ABI: n_link_reason = n_link_reason::ABI;
pub const N_LINK_REASON_KIND: n_link_reason = n_link_reason::KIND;
pub const N_LINK_REASON_CONFLICT: n_link_reason = n_link_reason::CONFLICT;
pub const N_LINK_REASON_RUNTIME: n_link_reason = n_link_reason::RUNTIME;
/// 結び付けの失敗。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_link_failure {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub reason: n_link_reason,
    pub major: u32,
    pub minor: u32,
    pub reserved_1: u32,
    /// 要求を持っていたイメージの文書の名前。
    pub image: [u8; 128],
    /// 足りないプロバイダー。
    pub provider: [u8; 128],
    /// 足りないシンボル（symbol のほかは空）。
    pub symbol: [u8; 256],
}
impl Default for n_link_failure {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_LINK_FAILURE_FIRST_BYTES: u32 = 536;
const _: () = assert!(core::mem::size_of::<n_link_failure>() == 536);
const _: () = assert!(core::mem::offset_of!(n_link_failure, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_link_failure, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_link_failure, reason) == 8);
const _: () = assert!(core::mem::offset_of!(n_link_failure, major) == 12);
const _: () = assert!(core::mem::offset_of!(n_link_failure, minor) == 16);
const _: () = assert!(core::mem::offset_of!(n_link_failure, reserved_1) == 20);
const _: () = assert!(core::mem::offset_of!(n_link_failure, image) == 24);
const _: () = assert!(core::mem::offset_of!(n_link_failure, provider) == 152);
const _: () = assert!(core::mem::offset_of!(n_link_failure, symbol) == 280);
/// 結び付けの表を重ねる下の表。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_binding_under(pub u32);
impl n_binding_under {
    /// 呼ぶ側のプロセスの表。
    pub const PROCESS: n_binding_under = n_binding_under(0);
    /// 今の既定の表。
    pub const DEFAULT: n_binding_under = n_binding_under(1);
}
pub const N_BINDING_UNDER_PROCESS: n_binding_under = n_binding_under::PROCESS;
pub const N_BINDING_UNDER_DEFAULT: n_binding_under = n_binding_under::DEFAULT;
unsafe extern "C" {
    /// 実装の読み込み：読むために開いた文書 document のライブラリーを、そのイメージが提供するプロバイダーをほかのイメージの
    /// 要求に使わない形でこのプロセスへ読み込み、init を済ませて image に書く。ライブラリーの要求は表 table（負はプロセスの
    /// 表）で結ぶ。同じ文書を同じ結び付けで読み込めば同じイメージになり、イメージはプロセスの終わりまで残る。イメージが
    /// provider の major を minor 以上の版で提供しなければ wrong_generation で、何も読み込まない。SINGLE のプロバイダーを提供する
    /// イメージは読み込まない。実行できる記憶を新しく作る権利が要る。init の待ちの輪は init_cycle。結び付けの失敗の中身は
    /// image_failure で読む。
    pub fn n_image_load(document: n_document, table: n_handle, provider: *const u8, provider_bytes: usize, major: u32, minor: u32, image: *mut n_image) -> n_result;
    /// 依存の読み込み：image_load と同じだが、イメージのプロバイダーをほかのイメージの要求にも使い、契約の版は照らさない。
    /// 文書はライブラリーか、ドライバー（.NDRV。DDK のホストが読み、入口は image の entry）のイメージ。
    pub fn n_image_load_dependency(document: n_document, table: n_handle, image: *mut n_image) -> n_result;
    /// 拡張ポイントからの読み込み：今のマシンの世代、続けてこのプロセスの利用者の世代の順に、拡張ポイント point と major と
    /// 鍵 key で実装を引き、そのパッケージの表で image_load の形で読み込む。世代の検証を通った文書なので、実行できる記憶を
    /// 新しく作る権利は要らない。実装が無ければ not_found。
    pub fn n_extension_load(point: *const u8, point_bytes: usize, major: u32, key: *const u8, key_bytes: usize, image: *mut n_image) -> n_result;
    /// 呼んだスレッドの最後の結び付けの失敗：最後に呼んだ image_load、image_load_dependency、extension_load、app_launch、
    /// run_wait が結び付けで失敗していれば、その理由。成功したか、結び付けでない理由で失敗していれば not_found。
    pub fn n_image_failure(failure: *mut n_link_failure) -> n_result;
    /// 読むために開いたライブラリーの文書の全部のプロバイダーを下の表 under に重ねた、変わらない結び付けの表。image_load の
    /// table に渡し、拡張に同梱した私的な依存を呼ぶ側の表で結ぶ。OS の印を持つ項を置き換える文書があれば denied、同じ名前と
    /// major を二つの文書が提供するか、下の表の文書の一部のプロバイダーだけを置き換えれば invalid。
    pub fn n_binding_table_create(under: n_binding_under, documents: *const n_document, documents_count: usize, result: *mut n_binding) -> n_result;
    /// 読むために開いた文書と同じ中身（文書と版）のイメージをマップしているアプリのうち、呼ぶ側の身元が届くものの識別子を
    /// ids の容量まで書き、全部の数を返す（更新の後に古い版を使い続けているアプリの一覧）。
    pub fn n_image_users(document: n_document, ids: *mut u64, ids_capacity: usize) -> n_result;
    /// ベースが base のイメージの、プロバイダー provider のエクスポート name の番地（転送のエクスポートは行き先の番地）。
    /// provider が空なら、イメージの中を名前だけで引き、名前が二つのプロバイダーにあれば invalid（無いことと分け、呼ぶ側が
    /// provider を名指して引き直せるようにする）。nocturne.abi のシンボルは返さない。
    pub fn n_image_symbol(base: usize, provider: *const u8, provider_bytes: usize, name: *const u8, name_bytes: usize) -> n_result;
    /// address を含むイメージ（エントリーイメージも）。どのイメージにも無ければ not_found。ロックを取らず、どのスレッドの
    /// どこからでも待たない（巻き戻し、落ちた時の報告、締め切りのスレッドが使う）。
    pub fn n_image_for_address(address: usize, image: *mut n_image) -> n_result;
    /// プロセスの中の、SINGLE の名前 name と major の組の提供者のイメージ。組が SINGLE でないか、提供者が無ければ not_found。
    pub fn n_image_for_provider(name: *const u8, name_bytes: usize, major: u32, image: *mut n_image) -> n_result;
    /// ベースが base のイメージの全体の範囲 [base, base + span)。image_prepare に渡す。
    pub fn n_image_range(base: usize, range: *mut n_range) -> n_result;
    /// 締め切りのスレッドの前に、範囲の並びのページを作って固定する：CODE と CONSTANT、RELOCATED と DATA の私的なページ、DATA の
    /// 0 の部分と、それらをマップするページの表。新しく固定する頁は区画の固定できる量に数える。作る頁はアクセスと同じ道で
    /// 約束（memory_commit）の外の空きから取り、約束を持つほかの頁の frame を減らさない。固定できる量を超えるか、作る頁と
    /// その頁の表の frame が今空いていなければ no_memory で、何も固定しない。どれかのイメージの外の頁を含む範囲は invalid で、
    /// 何も固定しない。固定は image_release かプロセスの終わりまで続く。
    pub fn n_image_prepare(ranges: *const n_range, ranges_count: usize) -> n_result;
    /// 範囲を順に解く。固定していないページを含む範囲で invalid を返し、それより前の範囲は解けたままにする。
    pub fn n_image_release(ranges: *const n_range, ranges_count: usize) -> n_result;
    /// プロセスの振る舞いの版：プログラムのイメージが name の major を要求していれば、組んだ時の minor。要求していなければ、
    /// プロセスの SINGLE の提供者の minor。どちらでもなければ not_found。
    pub fn n_process_built(name: *const u8, name_bytes: usize, major: u32) -> n_result;
    /// プロセスに結んだ、SINGLE の name の major の提供者（中核のライブラリーなど）の minor。無ければ not_found。新しい欄と列挙の
    /// 値を使う前に、使う側が確かめる。
    pub fn n_provider_minor(name: *const u8, name_bytes: usize, major: u32) -> n_result;
}

// ---- input ----

/// 装置の種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_input_kind(pub u32);
impl n_input_kind {
    pub const KEYBOARD: n_input_kind = n_input_kind(1 << 0);
    /// マウスなど、相対の動きと絶対の位置の指。
    pub const POINTER: n_input_kind = n_input_kind(1 << 1);
    /// 接触板：指の動きを指の動きと滑りに直して窓へ渡す。
    pub const TOUCHPAD: n_input_kind = n_input_kind(1 << 3);
    pub const TOUCHSCREEN: n_input_kind = n_input_kind(1 << 4);
    pub const PEN: n_input_kind = n_input_kind(1 << 5);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_input_kind = n_input_kind(59);
    pub const fn contains(self, other: n_input_kind) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_input_kind {
    type Output = n_input_kind;
    fn bitor(self, o: n_input_kind) -> n_input_kind {
        n_input_kind(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_input_kind {
    type Output = n_input_kind;
    fn bitand(self, o: n_input_kind) -> n_input_kind {
        n_input_kind(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_input_kind {
    fn bitor_assign(&mut self, o: n_input_kind) {
        self.0 |= o.0;
    }
}
pub const N_INPUT_KIND_KEYBOARD: n_input_kind = n_input_kind::KEYBOARD;
pub const N_INPUT_KIND_POINTER: n_input_kind = n_input_kind::POINTER;
pub const N_INPUT_KIND_TOUCHPAD: n_input_kind = n_input_kind::TOUCHPAD;
pub const N_INPUT_KIND_TOUCHSCREEN: n_input_kind = n_input_kind::TOUCHSCREEN;
pub const N_INPUT_KIND_PEN: n_input_kind = n_input_kind::PEN;
/// 装置の能力。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_input_ability(pub u32);
impl n_input_ability {
    /// 縦の wheel。
    pub const WHEEL: n_input_ability = n_input_ability(1 << 0);
    /// 横の wheel。
    pub const HORIZONTAL_WHEEL: n_input_ability = n_input_ability(1 << 1);
    /// wheel が刻みの一部を出す（HID の Resolution Multiplier）。
    pub const WHEEL_FINE: n_input_ability = n_input_ability(1 << 2);
    pub const PRESSURE: n_input_ability = n_input_ability(1 << 3);
    pub const TILT: n_input_ability = n_input_ability(1 << 4);
    pub const TWIST: n_input_ability = n_input_ability(1 << 5);
    /// ペンが面に触れる前の位置を出す。
    pub const HOVER: n_input_ability = n_input_ability(1 << 6);
    pub const ERASER: n_input_ability = n_input_ability(1 << 7);
    /// 位置が絶対（タブレット、仮想の指）。
    pub const ABSOLUTE: n_input_ability = n_input_ability(1 << 8);
    /// Caps Lock などの光がある。
    pub const LIGHTS: n_input_ability = n_input_ability(1 << 9);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_input_ability = n_input_ability(1023);
    pub const fn contains(self, other: n_input_ability) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_input_ability {
    type Output = n_input_ability;
    fn bitor(self, o: n_input_ability) -> n_input_ability {
        n_input_ability(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_input_ability {
    type Output = n_input_ability;
    fn bitand(self, o: n_input_ability) -> n_input_ability {
        n_input_ability(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_input_ability {
    fn bitor_assign(&mut self, o: n_input_ability) {
        self.0 |= o.0;
    }
}
pub const N_INPUT_ABILITY_WHEEL: n_input_ability = n_input_ability::WHEEL;
pub const N_INPUT_ABILITY_HORIZONTAL_WHEEL: n_input_ability = n_input_ability::HORIZONTAL_WHEEL;
pub const N_INPUT_ABILITY_WHEEL_FINE: n_input_ability = n_input_ability::WHEEL_FINE;
pub const N_INPUT_ABILITY_PRESSURE: n_input_ability = n_input_ability::PRESSURE;
pub const N_INPUT_ABILITY_TILT: n_input_ability = n_input_ability::TILT;
pub const N_INPUT_ABILITY_TWIST: n_input_ability = n_input_ability::TWIST;
pub const N_INPUT_ABILITY_HOVER: n_input_ability = n_input_ability::HOVER;
pub const N_INPUT_ABILITY_ERASER: n_input_ability = n_input_ability::ERASER;
pub const N_INPUT_ABILITY_ABSOLUTE: n_input_ability = n_input_ability::ABSOLUTE;
pub const N_INPUT_ABILITY_LIGHTS: n_input_ability = n_input_ability::LIGHTS;
/// つながっている入力の装置一つ。数の欄の 0 は「分からない」。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_input_device {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 装置の番号。つながっている間は変わらず、窓の事象の device と同じ。
    pub device: u32,
    pub kinds: n_input_kind,
    pub abilities: n_input_ability,
    pub vendor: u32,
    pub product: u32,
    /// 相対の動きの解像度。
    pub counts_per_inch_x: u32,
    pub counts_per_inch_y: u32,
    /// 面の物理の大きさ（μm）。
    pub surface_um_x: u32,
    pub surface_um_y: u32,
    /// 同時に出す接触の数。接触を出さない装置は 0。
    pub contacts_max: u32,
    /// 装置が申告した報告の最大の頻度。
    pub reports_per_second: u32,
    pub reserved_1: u32,
    /// 識別子。設定の装置ごとの記録と同じ語（USB は "usb:vvvv:pppp:xxxxxxxx:i"、I2C の HID は "acpi:<_HID>:<_UID>"）。
    pub id: *const u8,
    pub id_bytes: u64,
    /// 装置が名乗る名前。無ければ空。
    pub name: *const u8,
    pub name_bytes: u64,
}
impl Default for n_input_device {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_INPUT_DEVICE_FIRST_BYTES: u32 = 88;
const _: () = assert!(core::mem::size_of::<n_input_device>() == 88);
const _: () = assert!(core::mem::offset_of!(n_input_device, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_input_device, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_input_device, device) == 8);
const _: () = assert!(core::mem::offset_of!(n_input_device, kinds) == 12);
const _: () = assert!(core::mem::offset_of!(n_input_device, abilities) == 16);
const _: () = assert!(core::mem::offset_of!(n_input_device, vendor) == 20);
const _: () = assert!(core::mem::offset_of!(n_input_device, product) == 24);
const _: () = assert!(core::mem::offset_of!(n_input_device, counts_per_inch_x) == 28);
const _: () = assert!(core::mem::offset_of!(n_input_device, counts_per_inch_y) == 32);
const _: () = assert!(core::mem::offset_of!(n_input_device, surface_um_x) == 36);
const _: () = assert!(core::mem::offset_of!(n_input_device, surface_um_y) == 40);
const _: () = assert!(core::mem::offset_of!(n_input_device, contacts_max) == 44);
const _: () = assert!(core::mem::offset_of!(n_input_device, reports_per_second) == 48);
const _: () = assert!(core::mem::offset_of!(n_input_device, reserved_1) == 52);
const _: () = assert!(core::mem::offset_of!(n_input_device, id) == 56);
const _: () = assert!(core::mem::offset_of!(n_input_device, name) == 72);
/// 装置の一覧のスナップショット。項の文はこのオブジェクトの中を指し、放すまで有効。
#[repr(C)]
pub struct n_input_device_list {
    _opaque: [u8; 0],
}
unsafe extern "C" {
    /// つながっている入力の装置の一覧を取る。
    pub fn n_input_devices(result: *mut *mut n_input_device_list) -> n_result;
    /// 一覧の項の数。
    pub fn n_input_device_list_count(list: *mut n_input_device_list) -> usize;
    /// 一覧の index の項を item に書く。index が数を超えれば not_found。
    pub fn n_input_device_list_item(list: *mut n_input_device_list, index: usize, item: *mut n_input_device) -> n_result;
    /// 一覧のうち装置の番号が device の項の index。無ければ not_found。
    pub fn n_input_device_list_find(list: *mut n_input_device_list, device: u32) -> n_result;
    /// 一覧を放す。
    pub fn n_input_device_list_release(list: *mut n_input_device_list);
}

// ---- locale ----

/// 文の言葉と Intl の言語。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_language(pub u32);
impl n_language {
    pub const JAPANESE: n_language = n_language(0);
    pub const ENGLISH: n_language = n_language(1);
}
pub const N_LANGUAGE_JAPANESE: n_language = n_language::JAPANESE;
pub const N_LANGUAGE_ENGLISH: n_language = n_language::ENGLISH;
/// 地域：日付の順、時刻の形、数の区切り、通貨の既定。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_region(pub u32);
impl n_region {
    pub const JAPAN: n_region = n_region(0);
    pub const US: n_region = n_region(1);
    pub const UK: n_region = n_region(2);
}
pub const N_REGION_JAPAN: n_region = n_region::JAPAN;
pub const N_REGION_US: n_region = n_region::US;
pub const N_REGION_UK: n_region = n_region::UK;
/// 日付の順。of_region は地域に従う（設定の値だけ。locale の date_order は解いた値）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_date_order(pub u32);
impl n_date_order {
    pub const OF_REGION: n_date_order = n_date_order(0);
    pub const YMD: n_date_order = n_date_order(1);
    pub const MDY: n_date_order = n_date_order(2);
    pub const DMY: n_date_order = n_date_order(3);
}
pub const N_DATE_ORDER_OF_REGION: n_date_order = n_date_order::OF_REGION;
pub const N_DATE_ORDER_YMD: n_date_order = n_date_order::YMD;
pub const N_DATE_ORDER_MDY: n_date_order = n_date_order::MDY;
pub const N_DATE_ORDER_DMY: n_date_order = n_date_order::DMY;
/// 今の言語と書式。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_locale {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub language: n_language,
    pub region: n_region,
    /// ymd、mdy、dmy のどれか。
    pub date_order: n_date_order,
    /// 時刻を 12 時間の形で書く。
    pub clock_12: u8,
    /// 小数点の ASCII の文字。
    pub point: u8,
    /// 桁の区切りの ASCII の文字。
    pub group: u8,
    pub reserved_pad: u8,
    /// BCP 47 の言語のタグ："ja"、"en-US"、"en-GB"、"en"。ライブラリーの中の文字で、プロセスの終わりまで有効。
    pub tag: *const u8,
    pub tag_bytes: u64,
}
impl Default for n_locale {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_LOCALE_FIRST_BYTES: u32 = 40;
const _: () = assert!(core::mem::size_of::<n_locale>() == 40);
const _: () = assert!(core::mem::offset_of!(n_locale, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_locale, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_locale, language) == 8);
const _: () = assert!(core::mem::offset_of!(n_locale, region) == 12);
const _: () = assert!(core::mem::offset_of!(n_locale, date_order) == 16);
const _: () = assert!(core::mem::offset_of!(n_locale, clock_12) == 20);
const _: () = assert!(core::mem::offset_of!(n_locale, point) == 21);
const _: () = assert!(core::mem::offset_of!(n_locale, group) == 22);
const _: () = assert!(core::mem::offset_of!(n_locale, reserved_pad) == 23);
const _: () = assert!(core::mem::offset_of!(n_locale, tag) == 24);
/// 書式に渡す日付と時刻（地方時）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_calendar_time {
    /// 年（2026 なら 2026）。
    pub year: i32,
    /// 1〜12。
    pub month: u32,
    /// 1〜31。
    pub day: u32,
    /// 0（日曜）〜6。
    pub weekday: u32,
    pub hour: u32,
    pub minute: u32,
    pub second: u32,
    pub reserved: u32,
}
impl Default for n_calendar_time {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_calendar_time>() == 32);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, year) == 0);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, month) == 4);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, day) == 8);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, weekday) == 12);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, hour) == 16);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, minute) == 20);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, second) == 24);
const _: () = assert!(core::mem::offset_of!(n_calendar_time, reserved) == 28);
unsafe extern "C" {
    /// 今の言語と書式。
    pub fn n_locale_now(locale: *mut n_locale) -> n_result;
    /// 今の言語。
    pub fn n_language_now() -> n_language;
    /// 言語の BCP 47 の主言語の副タグ（RFC 5646 の 2.2.1）："ja"、"en"。全部の byte の数を返す。
    pub fn n_language_subtag(language: n_language, subtag: *mut u8, subtag_capacity: usize) -> n_result;
    /// 言語か書式の世代：変わるたびに増える。呼ぶと届いた見張りの知らせを取り、受け取れる状態を解く。
    pub fn n_locale_generation() -> u64;
    /// 言語か書式が変わると受け取れる（receivable）チャネル。プロセスに一つで、閉じない。
    pub fn n_language_watch(result: *mut n_channel) -> n_result;
    /// 短い日付："2026/11/07"、"11/07/2026"、"07/11/2026"。書いた文の全部の byte の数を返す（下の書式も同じ）。
    pub fn n_locale_date(date: *const n_calendar_time, text: *mut u8, text_capacity: usize) -> n_result;
    /// 時刻："21:05"、"午後 9:05"、"9:05 PM"。seconds が 1 なら秒も書く。
    pub fn n_locale_time(date: *const n_calendar_time, seconds: u8, text: *mut u8, text_capacity: usize) -> n_result;
    /// 曜日のある短い日付："11月7日（土）"、"Sat, Nov 7"。
    pub fn n_locale_day(date: *const n_calendar_time, text: *mut u8, text_capacity: usize) -> n_result;
    /// 年と曜日の名の全部を持つ日付："2026年11月7日 土曜日"、"Saturday, November 7, 2026"、"Saturday, 7 November 2026"。
    pub fn n_locale_long_date(date: *const n_calendar_time, text: *mut u8, text_capacity: usize) -> n_result;
    /// 地域と設定の桁の区切りで書いた整数。
    pub fn n_locale_number(value: i64, text: *mut u8, text_capacity: usize) -> n_result;
    /// 既定の優先言語の一覧："ja" や "en-US,en"。
    pub fn n_locale_languages(text: *mut u8, text_capacity: usize) -> n_result;
    /// 窓に出す結果コードの文を今の言語で（記録と CLI の行は result_text）。code は負でも正でもよい。
    pub fn n_locale_result(code: i64, text: *mut u8, text_capacity: usize) -> n_result;
    /// 結び付けの失敗（image_failure が読む）の文を今の言語で：理由と、持つ欄（要求を持っていたイメージ、プロバイダーと版、
    /// シンボル）。読み込みと起動が失敗した時に、窓と CLI の行に出す。
    pub fn n_locale_link_failure(failure: *const n_link_failure, text: *mut u8, text_capacity: usize) -> n_result;
    /// 今の言語の曜日の名（index は 0（日曜）〜6）。範囲の外は 0 byte。
    pub fn n_locale_weekday(index: u32, abbreviated: u8, text: *mut u8, text_capacity: usize) -> n_result;
    /// 今の言語の月の名（index は 0（1 月）〜11）。範囲の外は 0 byte。
    pub fn n_locale_month(index: u32, abbreviated: u8, text: *mut u8, text_capacity: usize) -> n_result;
}

// ---- machine ----

/// 機械の今。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_machine {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 記憶の全体と空き（byte）。
    pub total_memory: u64,
    pub free_memory: u64,
    /// カーネルのヒープが使う byte。
    pub heap_used: u64,
    /// 単調時計（ns）。
    pub uptime_ns: u64,
    /// スレッドの数。
    pub tasks: u32,
    /// 起動の画面の大きさ。
    pub screen_width: u32,
    pub screen_height: u32,
    pub reserved_1: u32,
    /// CPU の名前。
    pub cpu: [u8; 64],
    /// 系の名前と版。
    pub os: [u8; 64],
}
impl Default for n_machine {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_MACHINE_FIRST_BYTES: u32 = 184;
const _: () = assert!(core::mem::size_of::<n_machine>() == 184);
const _: () = assert!(core::mem::offset_of!(n_machine, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_machine, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_machine, total_memory) == 8);
const _: () = assert!(core::mem::offset_of!(n_machine, free_memory) == 16);
const _: () = assert!(core::mem::offset_of!(n_machine, heap_used) == 24);
const _: () = assert!(core::mem::offset_of!(n_machine, uptime_ns) == 32);
const _: () = assert!(core::mem::offset_of!(n_machine, tasks) == 40);
const _: () = assert!(core::mem::offset_of!(n_machine, screen_width) == 44);
const _: () = assert!(core::mem::offset_of!(n_machine, screen_height) == 48);
const _: () = assert!(core::mem::offset_of!(n_machine, reserved_1) == 52);
const _: () = assert!(core::mem::offset_of!(n_machine, cpu) == 56);
const _: () = assert!(core::mem::offset_of!(n_machine, os) == 120);
/// CPU の数。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_processors {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// ファームウェアが挙げる CPU。CPU の番号（cpu_index）はこれより小さい。
    pub detected: u32,
    /// 動いている CPU。
    pub online: u32,
    /// アプリのスレッドを走らせる CPU（動いている全部）。
    pub scheduler: u32,
    pub reserved_1: u32,
}
impl Default for n_processors {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PROCESSORS_FIRST_BYTES: u32 = 24;
const _: () = assert!(core::mem::size_of::<n_processors>() == 24);
const _: () = assert!(core::mem::offset_of!(n_processors, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_processors, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_processors, detected) == 8);
const _: () = assert!(core::mem::offset_of!(n_processors, online) == 12);
const _: () = assert!(core::mem::offset_of!(n_processors, scheduler) == 16);
const _: () = assert!(core::mem::offset_of!(n_processors, reserved_1) == 20);
unsafe extern "C" {
    /// 機械の今。
    pub fn n_machine_info(machine: *mut n_machine) -> n_result;
    /// CPU の数。
    pub fn n_cpu_info(processors: *mut n_processors) -> n_result;
    /// 系の乱数の溜めから data を埋め、書いた byte の数を返す。
    pub fn n_random(data: *mut u8, data_capacity: usize) -> n_result;
}

// ---- memory ----

/// 頁の大きさ（byte）：予約、commit、共有のページ、コードの領域の単位。
pub const N_PAGE_BYTES: u32 = 4096;
/// 頁の触れ方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_memory_access(pub u32);
impl n_memory_access {
    pub const READ: n_memory_access = n_memory_access(1);
    pub const READ_WRITE: n_memory_access = n_memory_access(2);
    /// 触れられない：番地だけの予約か、commit したまま触れさせない頁。
    pub const NONE: n_memory_access = n_memory_access(4);
}
pub const N_MEMORY_ACCESS_READ: n_memory_access = n_memory_access::READ;
pub const N_MEMORY_ACCESS_READ_WRITE: n_memory_access = n_memory_access::READ_WRITE;
pub const N_MEMORY_ACCESS_NONE: n_memory_access = n_memory_access::NONE;
/// memory_reserve の選び。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_memory_reserve_options(pub u32);
impl n_memory_reserve_options {
    /// 頁ごとの書き込みの記録を持つ（memory_written）。
    pub const WRITE_RECORD: n_memory_reserve_options = n_memory_reserve_options(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_memory_reserve_options = n_memory_reserve_options(1);
    pub const fn contains(self, other: n_memory_reserve_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_memory_reserve_options {
    type Output = n_memory_reserve_options;
    fn bitor(self, o: n_memory_reserve_options) -> n_memory_reserve_options {
        n_memory_reserve_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_memory_reserve_options {
    type Output = n_memory_reserve_options;
    fn bitand(self, o: n_memory_reserve_options) -> n_memory_reserve_options {
        n_memory_reserve_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_memory_reserve_options {
    fn bitor_assign(&mut self, o: n_memory_reserve_options) {
        self.0 |= o.0;
    }
}
pub const N_MEMORY_RESERVE_OPTIONS_WRITE_RECORD: n_memory_reserve_options = n_memory_reserve_options::WRITE_RECORD;
/// memory_written の選び。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_memory_written_options(pub u32);
impl n_memory_written_options {
    /// 読んだ範囲の記録を消す。
    pub const RESET: n_memory_written_options = n_memory_written_options(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_memory_written_options = n_memory_written_options(1);
    pub const fn contains(self, other: n_memory_written_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_memory_written_options {
    type Output = n_memory_written_options;
    fn bitor(self, o: n_memory_written_options) -> n_memory_written_options {
        n_memory_written_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_memory_written_options {
    type Output = n_memory_written_options;
    fn bitand(self, o: n_memory_written_options) -> n_memory_written_options {
        n_memory_written_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_memory_written_options {
    fn bitor_assign(&mut self, o: n_memory_written_options) {
        self.0 |= o.0;
    }
}
pub const N_MEMORY_WRITTEN_OPTIONS_RESET: n_memory_written_options = n_memory_written_options::RESET;
/// コードの領域の区画の種類。プロセスのマップはどれも、書けて実行できることが無い。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_code_kind(pub u32);
impl n_code_kind {
    /// 読みと実行。
    pub const TEXT: n_code_kind = n_code_kind(1);
    /// 読みだけ。表はここに置く。
    pub const CONSTANT: n_code_kind = n_code_kind(2);
    /// 読み書き（実行しない）。
    pub const DATA: n_code_kind = n_code_kind(3);
}
pub const N_CODE_KIND_TEXT: n_code_kind = n_code_kind::TEXT;
pub const N_CODE_KIND_CONSTANT: n_code_kind = n_code_kind::CONSTANT;
pub const N_CODE_KIND_DATA: n_code_kind = n_code_kind::DATA;
/// コードの領域に入れる区画：領域の中の offset（頁の倍数）から bytes（頁へ切り上げる）を、番地 content の頭の
/// content_bytes byte で埋め、残りを 0 にする。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_code_segment {
    pub offset: u64,
    pub bytes: u64,
    pub content: usize,
    pub content_bytes: u64,
    pub kind: n_code_kind,
    pub reserved: u32,
}
impl Default for n_code_segment {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_code_segment>() == 40);
const _: () = assert!(core::mem::offset_of!(n_code_segment, offset) == 0);
const _: () = assert!(core::mem::offset_of!(n_code_segment, bytes) == 8);
const _: () = assert!(core::mem::offset_of!(n_code_segment, content) == 16);
const _: () = assert!(core::mem::offset_of!(n_code_segment, content_bytes) == 24);
const _: () = assert!(core::mem::offset_of!(n_code_segment, kind) == 32);
const _: () = assert!(core::mem::offset_of!(n_code_segment, reserved) == 36);
/// 同じ入れの constant の区画の中の [offset, offset + bytes) にある表。bytes が 0 なら表は無い。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_code_table {
    pub offset: u64,
    pub bytes: u64,
}
impl Default for n_code_table {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_code_table>() == 16);
const _: () = assert!(core::mem::offset_of!(n_code_table, offset) == 0);
const _: () = assert!(core::mem::offset_of!(n_code_table, bytes) == 8);
/// 名の表（code_tables の names）の一項：入れた後の番地の範囲 [start, start + bytes)（同じ入れの text の区画の中）と、
/// 名の文字の表の頭からの [text, text + text_bytes) の UTF-8。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_code_name {
    pub start: u64,
    pub bytes: u64,
    pub text: u64,
    pub text_bytes: u64,
}
impl Default for n_code_name {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_code_name>() == 32);
const _: () = assert!(core::mem::offset_of!(n_code_name, start) == 0);
const _: () = assert!(core::mem::offset_of!(n_code_name, bytes) == 8);
const _: () = assert!(core::mem::offset_of!(n_code_name, text) == 16);
const _: () = assert!(core::mem::offset_of!(n_code_name, text_bytes) == 24);
/// コードの入れに添える表（docs/nocturne-native-abi.md の §7）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_code_tables {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 起きると分かっている fault：命令の番地と再開先の番地の組の昇順の並び。
    pub faults: n_code_table,
    /// DWARF の CFI（CIE と FDE の並び）。プロセスが巻き戻しに登録する。
    pub unwind: n_code_table,
    /// 関数の入口の番地（u64）の昇順の並び。
    pub entries: n_code_table,
    /// 関数の名：code_name の並び（start の昇順で重ならない）。
    pub names: n_code_table,
    /// 名の文字。
    pub text: n_code_table,
}
impl Default for n_code_tables {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_CODE_TABLES_FIRST_BYTES: u32 = 88;
const _: () = assert!(core::mem::size_of::<n_code_tables>() == 88);
const _: () = assert!(core::mem::offset_of!(n_code_tables, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_code_tables, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_code_tables, faults) == 8);
const _: () = assert!(core::mem::offset_of!(n_code_tables, unwind) == 24);
const _: () = assert!(core::mem::offset_of!(n_code_tables, entries) == 40);
const _: () = assert!(core::mem::offset_of!(n_code_tables, names) == 56);
const _: () = assert!(core::mem::offset_of!(n_code_tables, text) == 72);
unsafe extern "C" {
    /// bytes の番地を align（0 か、頁以上の 2 の冪）の倍数に予約し、その番地を返す。access が none なら番地だけで、frame を
    /// 約束しない（空きの記憶より大きくてよい）。read と read_write は全体を commit する。
    pub fn n_memory_reserve(bytes: usize, align: usize, access: n_memory_access, options: n_memory_reserve_options) -> n_result;
    /// 予約の中の頁に frame を約束する。frame は触れた時に付き、commit した頁に触れて記憶が足りずに終わることは無い。
    /// commit した頁を commit し直すと、中身を保って access だけが変わる。
    pub fn n_memory_commit(address: usize, bytes: usize, access: n_memory_access) -> n_result;
    /// frame と約束を返し、番地を残す（触れられない頁になり、次の commit で 0 の頁）。
    pub fn n_memory_decommit(address: usize, bytes: usize) -> n_result;
    /// commit した頁の access を変える（none も）。共有の写像では一つの写像の中で、その写像の access を越えない。
    pub fn n_memory_protect(address: usize, bytes: usize, access: n_memory_access) -> n_result;
    /// write_record の予約の頁のうち、前の reset の後に書かれた頁の bit を pages に置き（頁 i は pages[i / 64] の bit i % 64）、
    /// 範囲の全部の頁を表す語の数を返す。pages の容量を越える頁は読まず、reset もその分だけ効く。容量が 0 なら何も読まずに、
    /// reset は範囲の全部に効く。
    pub fn n_memory_written(address: usize, bytes: usize, pages: *mut u64, pages_capacity: usize, options: n_memory_written_options) -> n_result;
    /// 予約か共有の写像の全体を返す（一部は invalid）。
    pub fn n_memory_release(address: usize, bytes: usize) -> n_result;
    /// アプリの番地の空間の終わり（含まない）：このプロセスの記憶と写像の番地はどれもこれより下。機械と系が決める値で、
    /// 番地の幅を要るプログラムはここから読み、定数で持たない。
    pub fn n_memory_address_end() -> usize;
    /// ヒープ（malloc）の量：heap はヒープが持つ予約の byte、used は確保されたブロックの byte。
    pub fn n_heap_usage(heap: *mut usize, used: *mut usize);
    /// none で取ってどの頁も commit していない予約の全体をコードの領域にする。それからは予約の頁に memory_ の関数を使えない。
    /// ハンドルはほかのアプリへ渡せない。実行できる記憶を新しく作る権利が要る。
    pub fn n_code_create(reservation: usize, bytes: usize, result: *mut n_code) -> n_result;
    /// このプロセスがコードの領域を作れるか：実行できる記憶を新しく作る権利を持つか。持たなければ code_create と code_place は
    /// denied で断る。問いだけで、領域も予約も作らない。
    pub fn n_code_allowed() -> u8;
    /// 区画の中身を領域の新しい頁へコピーする。入れた頁は外すまで変わらない。区画の頁に前の入れが残っていれば invalid。
    pub fn n_code_install(code: n_code, segments: *const n_code_segment, segments_count: usize, tables: *const n_code_tables) -> n_result;
    /// [offset, offset + bytes) の入れを外す。入れの一部だけにかかれば invalid。ハンドルを閉じると全部が外れて予約が返る。
    pub fn n_code_remove(code: n_code, offset: usize, bytes: usize) -> n_result;
    /// content を、それだけを持つ新しいコードの領域へ text の区画として入れ、番地を address に書く。content は自分の番地に
    /// 依らないこと（中の参照は命令の番地からの差か、外の番地だけ）。閉じると入れと予約が返る。
    pub fn n_code_place(content: *const u8, content_count: usize, address: *mut usize, result: *mut n_code) -> n_result;
    /// bytes の共有のページを作る。ハンドルはチャネルの添え物（channel_send）でだけほかのアプリへ渡る。写像はハンドルを
    /// 閉じた後もページを持ち、写像の全体の memory_release で終わる。
    pub fn n_shared_create(bytes: usize, result: *mut n_shared) -> n_result;
    /// shared_create と同じだが、頁はどのマップする側が初めて触れても 0 で埋まる。
    pub fn n_shared_reserve(bytes: usize, result: *mut n_shared) -> n_result;
    /// 全部のページ（bytes は頁へ切り上げた大きさ）を read か read_write でマップし、マップした番地を返す。
    pub fn n_shared_map(shared: n_shared, bytes: usize, access: n_memory_access) -> n_result;
}

// ---- net ----

/// 住所の文字の一番長いもの（zone の付いた IPv6）の byte の数。
pub const N_NET_IP_TEXT_MAX: u32 = 63;
/// 住所の family。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_net_family(pub u8);
impl n_net_family {
    /// 住所が無い。socket の local では「両方の family の全部の住所」。
    pub const ANY: n_net_family = n_net_family(0);
    pub const IPV4: n_net_family = n_net_family(4);
    pub const IPV6: n_net_family = n_net_family(6);
}
pub const N_NET_FAMILY_ANY: n_net_family = n_net_family::ANY;
pub const N_NET_FAMILY_IPV4: n_net_family = n_net_family::IPV4;
pub const N_NET_FAMILY_IPV6: n_net_family = n_net_family::IPV6;
/// IP の住所。bytes は網の byte 順で、IPv4 は先の 4 byte（残りは 0）。範囲のある IPv6 の住所（link-local の単一の宛先と、
/// link の範囲の multicast：RFC 4291 の 2.5.6 と 2.7）は zone に adapter の id を持ち（RFC 4007 の 6）、ほかの住所の
/// zone は 0。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_ip {
    pub family: n_net_family,
    pub reserved: [u8; 3],
    pub zone: u32,
    pub bytes: [u8; 16],
}
impl Default for n_net_ip {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_net_ip>() == 24);
const _: () = assert!(core::mem::offset_of!(n_net_ip, family) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_ip, reserved) == 1);
const _: () = assert!(core::mem::offset_of!(n_net_ip, zone) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_ip, bytes) == 8);
/// 住所と port（この機械の byte 順）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_endpoint {
    pub ip: n_net_ip,
    pub port: u16,
    pub reserved: u16,
    pub reserved_2: u32,
}
impl Default for n_net_endpoint {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_net_endpoint>() == 32);
const _: () = assert!(core::mem::offset_of!(n_net_endpoint, ip) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_endpoint, port) == 24);
const _: () = assert!(core::mem::offset_of!(n_net_endpoint, reserved) == 26);
const _: () = assert!(core::mem::offset_of!(n_net_endpoint, reserved_2) == 28);
/// 住所と経路と DNS の server の出どころ。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_net_origin(pub u8);
impl n_net_origin {
    /// 網の核：loopback と IPv6 の link-local（RFC 4862 の 5.3）。
    pub const LINK: n_net_origin = n_net_origin(0);
    /// 利用者が決めた固定のもの（サービス network が入れる）。
    pub const MANUAL: n_net_origin = n_net_origin(1);
    /// DHCPv4（RFC 2131）の答え（サービス network が入れる）。
    pub const DHCP: n_net_origin = n_net_origin(2);
    /// 網の核：RA の接頭辞からの住所（RFC 4862 の 5.5.3）。
    pub const SLAAC: n_net_origin = n_net_origin(3);
    /// 網の核：一時の住所（RFC 8981）。
    pub const TEMPORARY: n_net_origin = n_net_origin(4);
    /// 網の核：RA の経路、接頭辞、RDNSS。
    pub const RA: n_net_origin = n_net_origin(5);
}
pub const N_NET_ORIGIN_LINK: n_net_origin = n_net_origin::LINK;
pub const N_NET_ORIGIN_MANUAL: n_net_origin = n_net_origin::MANUAL;
pub const N_NET_ORIGIN_DHCP: n_net_origin = n_net_origin::DHCP;
pub const N_NET_ORIGIN_SLAAC: n_net_origin = n_net_origin::SLAAC;
pub const N_NET_ORIGIN_TEMPORARY: n_net_origin = n_net_origin::TEMPORARY;
pub const N_NET_ORIGIN_RA: n_net_origin = n_net_origin::RA;
/// adapter の今。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_net_adapter_flags(pub u32);
impl n_net_adapter_flags {
    /// 装置がある。
    pub const PRESENT: n_net_adapter_flags = n_net_adapter_flags(1 << 0);
    /// link が上がっている。
    pub const LINK: n_net_adapter_flags = n_net_adapter_flags(1 << 1);
    /// この機械の中だけの adapter（127.0.0.0/8、::1）。
    pub const LOOPBACK: n_net_adapter_flags = n_net_adapter_flags(1 << 2);
    /// IPv6 が動いている。
    pub const IPV6: n_net_adapter_flags = n_net_adapter_flags(1 << 3);
    /// link の上の router が RA で M を言った：住所が DHCPv6 で得られる（RFC 4861 の 4.2）。
    pub const RA_MANAGED: n_net_adapter_flags = n_net_adapter_flags(1 << 4);
    /// RA の O：住所のほかの設定（DNS など）が DHCPv6 で得られる。
    pub const RA_OTHER: n_net_adapter_flags = n_net_adapter_flags(1 << 5);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_net_adapter_flags = n_net_adapter_flags(63);
    pub const fn contains(self, other: n_net_adapter_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_net_adapter_flags {
    type Output = n_net_adapter_flags;
    fn bitor(self, o: n_net_adapter_flags) -> n_net_adapter_flags {
        n_net_adapter_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_net_adapter_flags {
    type Output = n_net_adapter_flags;
    fn bitand(self, o: n_net_adapter_flags) -> n_net_adapter_flags {
        n_net_adapter_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_net_adapter_flags {
    fn bitor_assign(&mut self, o: n_net_adapter_flags) {
        self.0 |= o.0;
    }
}
pub const N_NET_ADAPTER_FLAGS_PRESENT: n_net_adapter_flags = n_net_adapter_flags::PRESENT;
pub const N_NET_ADAPTER_FLAGS_LINK: n_net_adapter_flags = n_net_adapter_flags::LINK;
pub const N_NET_ADAPTER_FLAGS_LOOPBACK: n_net_adapter_flags = n_net_adapter_flags::LOOPBACK;
pub const N_NET_ADAPTER_FLAGS_IPV6: n_net_adapter_flags = n_net_adapter_flags::IPV6;
pub const N_NET_ADAPTER_FLAGS_RA_MANAGED: n_net_adapter_flags = n_net_adapter_flags::RA_MANAGED;
pub const N_NET_ADAPTER_FLAGS_RA_OTHER: n_net_adapter_flags = n_net_adapter_flags::RA_OTHER;
/// adapter。id は起動の間保たれ、装置が去っても present の落ちた記録が残る。id は 1 から、loopback は 1。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_adapter {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub id: u32,
    pub flags: n_net_adapter_flags,
    /// Ethernet の局の番地。loopback は 0。
    pub mac: [u8; 6],
    pub reserved_1: u16,
    /// 今の IP の MTU（link の頭を除く）。
    pub mtu: u32,
    /// 装置が受けられる最大。
    pub mtu_max: u32,
    /// link の速さ（bit/s）。0 は知らない。
    pub speed: u64,
    pub tx_queues: u32,
    pub rx_queues: u32,
    /// 実装の名と番号（"<実装の名>.0"）。
    pub name: [u8; 32],
    /// 装置の場所（"pci 0000:03:00.0"）。
    pub location: [u8; 48],
}
impl Default for n_net_adapter {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_ADAPTER_FIRST_BYTES: u32 = 128;
const _: () = assert!(core::mem::size_of::<n_net_adapter>() == 128);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, id) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, flags) == 12);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, mac) == 16);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, reserved_1) == 22);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, mtu) == 24);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, mtu_max) == 28);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, speed) == 32);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, tx_queues) == 40);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, rx_queues) == 44);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, name) == 48);
const _: () = assert!(core::mem::offset_of!(n_net_adapter, location) == 80);
/// adapter の数。起動からの累積で、減らない。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_stats {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub rx_frames: u64,
    pub rx_bytes: u64,
    pub rx_multicast: u64,
    pub rx_dropped: u64,
    pub rx_errors: u64,
    pub tx_frames: u64,
    pub tx_bytes: u64,
    pub tx_dropped: u64,
    pub tx_errors: u64,
}
impl Default for n_net_stats {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_STATS_FIRST_BYTES: u32 = 80;
const _: () = assert!(core::mem::size_of::<n_net_stats>() == 80);
const _: () = assert!(core::mem::offset_of!(n_net_stats, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_stats, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_stats, rx_frames) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_stats, rx_bytes) == 16);
const _: () = assert!(core::mem::offset_of!(n_net_stats, rx_multicast) == 24);
const _: () = assert!(core::mem::offset_of!(n_net_stats, rx_dropped) == 32);
const _: () = assert!(core::mem::offset_of!(n_net_stats, rx_errors) == 40);
const _: () = assert!(core::mem::offset_of!(n_net_stats, tx_frames) == 48);
const _: () = assert!(core::mem::offset_of!(n_net_stats, tx_bytes) == 56);
const _: () = assert!(core::mem::offset_of!(n_net_stats, tx_dropped) == 64);
const _: () = assert!(core::mem::offset_of!(n_net_stats, tx_errors) == 72);
/// 住所の状態（RFC 4862 の 2）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_net_address_state(pub u8);
impl n_net_address_state {
    /// 重なりを確かめている（IPv6 は DAD、IPv4 は RFC 5227 の probe）。送りの元にも受けの宛先にも使わない。
    pub const TENTATIVE: n_net_address_state = n_net_address_state(0);
    pub const PREFERRED: n_net_address_state = n_net_address_state(1);
    /// 新しい接続の元にしない（RFC 4862 の 5.5.4）。
    pub const DEPRECATED: n_net_address_state = n_net_address_state(2);
    /// 重なりが見つかった。使わない。
    pub const DUPLICATE: n_net_address_state = n_net_address_state(3);
}
pub const N_NET_ADDRESS_STATE_TENTATIVE: n_net_address_state = n_net_address_state::TENTATIVE;
pub const N_NET_ADDRESS_STATE_PREFERRED: n_net_address_state = n_net_address_state::PREFERRED;
pub const N_NET_ADDRESS_STATE_DEPRECATED: n_net_address_state = n_net_address_state::DEPRECATED;
pub const N_NET_ADDRESS_STATE_DUPLICATE: n_net_address_state = n_net_address_state::DUPLICATE;
/// 住所の表の一つ。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_address {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub adapter: u32,
    /// 接頭辞の bit の数（on-link の網）。
    pub prefix: u8,
    pub state: n_net_address_state,
    pub origin: n_net_origin,
    pub reserved_1: u8,
    pub ip: n_net_ip,
    /// 単調時計の ns。clock_never は期限なし。
    pub preferred_until: u64,
    /// 過ぎたら消える。
    pub valid_until: u64,
}
impl Default for n_net_address {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_ADDRESS_FIRST_BYTES: u32 = 56;
const _: () = assert!(core::mem::size_of::<n_net_address>() == 56);
const _: () = assert!(core::mem::offset_of!(n_net_address, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_address, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_address, adapter) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_address, prefix) == 12);
const _: () = assert!(core::mem::offset_of!(n_net_address, state) == 13);
const _: () = assert!(core::mem::offset_of!(n_net_address, origin) == 14);
const _: () = assert!(core::mem::offset_of!(n_net_address, reserved_1) == 15);
const _: () = assert!(core::mem::offset_of!(n_net_address, ip) == 16);
const _: () = assert!(core::mem::offset_of!(n_net_address, preferred_until) == 40);
const _: () = assert!(core::mem::offset_of!(n_net_address, valid_until) == 48);
/// 経路の表の一つ。宛先に合う経路のうち、接頭辞の一番長いもの、その中で metric の一番小さいものが使われる。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_route {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 宛先の網。接頭辞の外の bit は 0。
    pub destination: n_net_ip,
    /// 次の router。family が any なら宛先は link の上。
    pub gateway: n_net_ip,
    pub adapter: u32,
    pub metric: u32,
    pub prefix: u8,
    pub origin: n_net_origin,
    pub reserved_1: [u8; 2],
    /// 経路の MTU（RA の MTU の項、Path MTU の知らせ）。0 は adapter の MTU。
    pub mtu: u32,
    pub valid_until: u64,
}
impl Default for n_net_route {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_ROUTE_FIRST_BYTES: u32 = 80;
const _: () = assert!(core::mem::size_of::<n_net_route>() == 80);
const _: () = assert!(core::mem::offset_of!(n_net_route, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_route, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_route, destination) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_route, gateway) == 32);
const _: () = assert!(core::mem::offset_of!(n_net_route, adapter) == 56);
const _: () = assert!(core::mem::offset_of!(n_net_route, metric) == 60);
const _: () = assert!(core::mem::offset_of!(n_net_route, prefix) == 64);
const _: () = assert!(core::mem::offset_of!(n_net_route, origin) == 65);
const _: () = assert!(core::mem::offset_of!(n_net_route, reserved_1) == 66);
const _: () = assert!(core::mem::offset_of!(n_net_route, mtu) == 68);
const _: () = assert!(core::mem::offset_of!(n_net_route, valid_until) == 72);
/// 近隣の状態（ARP、RFC 826。NDP、RFC 4861 の 7.3.2）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_net_neighbor_state(pub u8);
impl n_net_neighbor_state {
    /// 尋ねている。
    pub const INCOMPLETE: n_net_neighbor_state = n_net_neighbor_state(0);
    pub const REACHABLE: n_net_neighbor_state = n_net_neighbor_state(1);
    pub const STALE: n_net_neighbor_state = n_net_neighbor_state(2);
    pub const DELAY: n_net_neighbor_state = n_net_neighbor_state(3);
    pub const PROBE: n_net_neighbor_state = n_net_neighbor_state(4);
}
pub const N_NET_NEIGHBOR_STATE_INCOMPLETE: n_net_neighbor_state = n_net_neighbor_state::INCOMPLETE;
pub const N_NET_NEIGHBOR_STATE_REACHABLE: n_net_neighbor_state = n_net_neighbor_state::REACHABLE;
pub const N_NET_NEIGHBOR_STATE_STALE: n_net_neighbor_state = n_net_neighbor_state::STALE;
pub const N_NET_NEIGHBOR_STATE_DELAY: n_net_neighbor_state = n_net_neighbor_state::DELAY;
pub const N_NET_NEIGHBOR_STATE_PROBE: n_net_neighbor_state = n_net_neighbor_state::PROBE;
/// 近隣の表の一つ。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_neighbor {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub adapter: u32,
    pub state: n_net_neighbor_state,
    /// IPv6：相手が router と言った（NA の R、RFC 4861 の 4.4）。
    pub router: u8,
    pub mac: [u8; 6],
    pub ip: n_net_ip,
    pub reserved_1: u32,
}
impl Default for n_net_neighbor {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_NEIGHBOR_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_net_neighbor>() == 48);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, adapter) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, state) == 12);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, router) == 13);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, mac) == 14);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, ip) == 20);
const _: () = assert!(core::mem::offset_of!(n_net_neighbor, reserved_1) == 44);
/// 名前引きが聞く recursive の DNS の server。並びは manual、dhcp、ra の順（RFC 8106 の 5.3.1）、同じ出どころの中は
/// 着いた順。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_dns_server {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub adapter: u32,
    pub origin: n_net_origin,
    pub reserved_1: [u8; 3],
    pub ip: n_net_ip,
    pub valid_until: u64,
}
impl Default for n_net_dns_server {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_DNS_SERVER_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_net_dns_server>() == 48);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, adapter) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, origin) == 12);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, reserved_1) == 13);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, ip) == 16);
const _: () = assert!(core::mem::offset_of!(n_net_dns_server, valid_until) == 40);
/// 送りの元の選び（net_source）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_net_source_flags(pub u32);
impl n_net_source_flags {
    /// 一時の住所より公の住所を好む（RFC 6724 の Rule 7 を逆にする）。
    pub const PUBLIC: n_net_source_flags = n_net_source_flags(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_net_source_flags = n_net_source_flags(1);
    pub const fn contains(self, other: n_net_source_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_net_source_flags {
    type Output = n_net_source_flags;
    fn bitor(self, o: n_net_source_flags) -> n_net_source_flags {
        n_net_source_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_net_source_flags {
    type Output = n_net_source_flags;
    fn bitand(self, o: n_net_source_flags) -> n_net_source_flags {
        n_net_source_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_net_source_flags {
    fn bitor_assign(&mut self, o: n_net_source_flags) {
        self.0 |= o.0;
    }
}
pub const N_NET_SOURCE_FLAGS_PUBLIC: n_net_source_flags = n_net_source_flags::PUBLIC;
/// UDP の socket。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_udp {
    pub handle: i32,
}
/// datagram か誤りの知らせが待っている。
pub const N_UDP_RECEIVABLE: u32 = 1;
/// 送りが入る。
pub const N_UDP_SENDABLE: u32 = 2;
/// TCP の接続か listener。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_tcp {
    pub handle: i32,
}
/// 受けるバイト、相手の終わり、受ける接続がある。接続が終わった時も立つ。
pub const N_TCP_RECEIVABLE: u32 = 1;
/// 送りが入る。接続が立った。
pub const N_TCP_SENDABLE: u32 = 2;
/// 接続が終わった。
pub const N_TCP_CLOSED: u32 = 4;
/// ICMP の echo（RFC 792、RFC 4443 の 4.1）の socket。identifier はカーネルが socket ごとに決める。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_echo {
    pub handle: i32,
}
/// 答えが待っている。
pub const N_ECHO_RECEIVABLE: u32 = 1;
/// 送りが入る。
pub const N_ECHO_SENDABLE: u32 = 2;
/// udp_receive が受けた記録：datagram か、送った datagram への誤りの知らせ（ICMP の誤りか、宛先の近隣の番地を解決
/// できずに落とした datagram）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_udp_received {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// datagram の元。知らせは送った datagram の宛先。
    pub from: n_net_endpoint,
    /// datagram の宛先だった住所（multicast と broadcast もありうる）。知らせは送った datagram の元の住所。
    pub to: n_net_ip,
    /// 着いた adapter。
    pub adapter: u32,
    /// 0 は datagram。知らせはその結果コードの負の値：unreachable、connection_refused、unsupported（宛先が UDP を
    /// 持たない）、denied（管理の上の禁止）、timeout（hop の数か組み直しの時間切れ）、protocol（頭の引数の誤り）、
    /// too_large（道の MTU が mtu まで下がった）。
    pub result: i32,
    /// datagram の長さ（知らせは含めた元の data の長さ）。data の容量より長ければ入った分だけ書いた。
    pub length: u64,
    /// result が too_large の知らせの道の MTU（IP の頭を含む byte）。ほかは 0。
    pub mtu: u32,
    pub reserved_1: u32,
}
impl Default for n_udp_received {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_UDP_RECEIVED_FIRST_BYTES: u32 = 88;
const _: () = assert!(core::mem::size_of::<n_udp_received>() == 88);
const _: () = assert!(core::mem::offset_of!(n_udp_received, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_udp_received, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_udp_received, from) == 8);
const _: () = assert!(core::mem::offset_of!(n_udp_received, to) == 40);
const _: () = assert!(core::mem::offset_of!(n_udp_received, adapter) == 64);
const _: () = assert!(core::mem::offset_of!(n_udp_received, result) == 68);
const _: () = assert!(core::mem::offset_of!(n_udp_received, length) == 72);
const _: () = assert!(core::mem::offset_of!(n_udp_received, mtu) == 80);
const _: () = assert!(core::mem::offset_of!(n_udp_received, reserved_1) == 84);
/// TCP の接続の状態（RFC 9293）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_tcp_state(pub u32);
impl n_tcp_state {
    pub const LISTEN: n_tcp_state = n_tcp_state(0);
    pub const SYN_SENT: n_tcp_state = n_tcp_state(1);
    pub const SYN_RECEIVED: n_tcp_state = n_tcp_state(2);
    pub const ESTABLISHED: n_tcp_state = n_tcp_state(3);
    pub const FIN_WAIT_1: n_tcp_state = n_tcp_state(4);
    pub const FIN_WAIT_2: n_tcp_state = n_tcp_state(5);
    pub const CLOSE_WAIT: n_tcp_state = n_tcp_state(6);
    pub const CLOSING: n_tcp_state = n_tcp_state(7);
    pub const LAST_ACK: n_tcp_state = n_tcp_state(8);
    pub const TIME_WAIT: n_tcp_state = n_tcp_state(9);
    pub const CLOSED: n_tcp_state = n_tcp_state(10);
}
pub const N_TCP_STATE_LISTEN: n_tcp_state = n_tcp_state::LISTEN;
pub const N_TCP_STATE_SYN_SENT: n_tcp_state = n_tcp_state::SYN_SENT;
pub const N_TCP_STATE_SYN_RECEIVED: n_tcp_state = n_tcp_state::SYN_RECEIVED;
pub const N_TCP_STATE_ESTABLISHED: n_tcp_state = n_tcp_state::ESTABLISHED;
pub const N_TCP_STATE_FIN_WAIT_1: n_tcp_state = n_tcp_state::FIN_WAIT_1;
pub const N_TCP_STATE_FIN_WAIT_2: n_tcp_state = n_tcp_state::FIN_WAIT_2;
pub const N_TCP_STATE_CLOSE_WAIT: n_tcp_state = n_tcp_state::CLOSE_WAIT;
pub const N_TCP_STATE_CLOSING: n_tcp_state = n_tcp_state::CLOSING;
pub const N_TCP_STATE_LAST_ACK: n_tcp_state = n_tcp_state::LAST_ACK;
pub const N_TCP_STATE_TIME_WAIT: n_tcp_state = n_tcp_state::TIME_WAIT;
pub const N_TCP_STATE_CLOSED: n_tcp_state = n_tcp_state::CLOSED;
/// TCP の接続の今。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_tcp_status {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub state: n_tcp_state,
    /// closed：0 は順に閉じた。負の結果コードは終わったわけ。
    pub result: i32,
    /// 送る segment の payload の上限。
    pub mss: u32,
    /// 輻輳の窓（byte）。
    pub cwnd: u32,
    /// 相手の受けの窓（byte）。
    pub send_window: u32,
    /// 同じ segment を R1（3 回）送り直して答えが無い（RFC 9293 の 3.8.3 の (e)）。
    pub stalled: u32,
    /// RFC 6298 の SRTT。
    pub srtt_ns: u64,
    /// RFC 6298 の RTTVAR。
    pub rttvar_ns: u64,
    /// 送りの輪にあり、まだ送っていない byte。
    pub unsent: u64,
    /// 送って確かめの来ていない byte。
    pub in_flight: u64,
    /// 受けの輪にあり、まだ読まれていない byte。
    pub readable: u64,
    /// 送り直した segment の数。
    pub retransmits: u64,
}
impl Default for n_tcp_status {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_TCP_STATUS_FIRST_BYTES: u32 = 80;
const _: () = assert!(core::mem::size_of::<n_tcp_status>() == 80);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, state) == 8);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, result) == 12);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, mss) == 16);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, cwnd) == 20);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, send_window) == 24);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, stalled) == 28);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, srtt_ns) == 32);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, rttvar_ns) == 40);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, unsent) == 48);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, in_flight) == 56);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, readable) == 64);
const _: () = assert!(core::mem::offset_of!(n_tcp_status, retransmits) == 72);
/// TCP の選び（tcp_configure）。keep-alive は RFC 9293 の 3.8.4：送ったものが全部確かめられ、何も受けず keepalive_idle の
/// ns が過ぎると探りを送る。答えの無い探りは、keepalive_interval が 0 なら接続の RTO（RFC 6298）を倍にしながら、0 で
/// なければその ns ごとに送り直す。keepalive_probes が 0 なら give_up が過ぎて二つ以上の探りに答えが無ければ、0 で
/// なければその数（2 から）の探りに答えが無ければ timeout で終わる。give_up は RFC 9293 の 3.8.3 の R2：同じ segment を
/// 送り直し続けてこの ns が過ぎると timeout で終わる（clock_never は終えない）。send_bytes と receive_bytes は輪の
/// 大きさで、0 は変えない。受けの輪は小さくならず、写した受けの輪の大きさは変わらない。listener の選びは受けた接続の
/// 初めの値。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_tcp_options {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub keepalive_idle: u64,
    pub keepalive_interval: u64,
    pub give_up: u64,
    pub keepalive_probes: u32,
    pub keepalive_on: u32,
    /// RFC 9293 の 3.7.4 の Nagle を使わない。
    pub no_delay: u32,
    pub reserved_1: u32,
    pub send_bytes: u64,
    pub receive_bytes: u64,
}
impl Default for n_tcp_options {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_TCP_OPTIONS_FIRST_BYTES: u32 = 64;
const _: () = assert!(core::mem::size_of::<n_tcp_options>() == 64);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, keepalive_idle) == 8);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, keepalive_interval) == 16);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, give_up) == 24);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, keepalive_probes) == 32);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, keepalive_on) == 36);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, no_delay) == 40);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, reserved_1) == 44);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, send_bytes) == 48);
const _: () = assert!(core::mem::offset_of!(n_tcp_options, receive_bytes) == 56);
/// keepalive_idle の初めの値（RFC 9293 の MUST-28 の 2 時間）。
pub const N_TCP_KEEPALIVE_START_IDLE: u64 = 7200000000000;
/// give_up の初めの値（RFC 9293 の SHLD-11 の 100 秒）。
pub const N_TCP_GIVE_UP_START: u64 = 100000000000;
/// TCP の送りの旗。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_tcp_send_flags(pub u32);
impl n_tcp_send_flags {
    /// まだ続く：小さな segment を出さずに次の送りを待つ。
    pub const MORE: n_tcp_send_flags = n_tcp_send_flags(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_tcp_send_flags = n_tcp_send_flags(1);
    pub const fn contains(self, other: n_tcp_send_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_tcp_send_flags {
    type Output = n_tcp_send_flags;
    fn bitor(self, o: n_tcp_send_flags) -> n_tcp_send_flags {
        n_tcp_send_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_tcp_send_flags {
    type Output = n_tcp_send_flags;
    fn bitand(self, o: n_tcp_send_flags) -> n_tcp_send_flags {
        n_tcp_send_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_tcp_send_flags {
    fn bitor_assign(&mut self, o: n_tcp_send_flags) {
        self.0 |= o.0;
    }
}
pub const N_TCP_SEND_FLAGS_MORE: n_tcp_send_flags = n_tcp_send_flags::MORE;
/// echo の答え。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_echo_reply {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub peer: n_net_ip,
    pub sequence: u16,
    pub hop_limit: u8,
    pub reserved_1: u8,
    pub reserved_2: u32,
}
impl Default for n_echo_reply {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_ECHO_REPLY_FIRST_BYTES: u32 = 40;
const _: () = assert!(core::mem::size_of::<n_echo_reply>() == 40);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, peer) == 8);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, sequence) == 32);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, hop_limit) == 34);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, reserved_1) == 35);
const _: () = assert!(core::mem::offset_of!(n_echo_reply, reserved_2) == 36);
/// 写した受けの輪。位置は減らない u64 で、位置 p の byte は address + p % bytes にあり、そこから bytes byte は一続きに
/// 読める（写しは 2 * bytes）。consumed から produced の前までが読める。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_ring {
    pub address: usize,
    pub bytes: u64,
    pub consumed: u64,
    pub produced: u64,
}
impl Default for n_net_ring {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_net_ring>() == 32);
const _: () = assert!(core::mem::offset_of!(n_net_ring, address) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_ring, bytes) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_ring, consumed) == 16);
const _: () = assert!(core::mem::offset_of!(n_net_ring, produced) == 24);
/// UDP の写した輪の一つの記録（udp_ring_read）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_udp_ring_record {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// datagram の元。知らせは送った datagram の宛先。
    pub from: n_net_endpoint,
    /// datagram の宛先だった住所。知らせは送った datagram の元の住所。
    pub to: n_net_ip,
    /// 着いた adapter。
    pub adapter: u32,
    /// data の長さ。
    pub length: u32,
    /// 0 は datagram。負の結果コードは誤りの知らせ（udp_received の result と同じ）。
    pub result: i32,
    /// result が too_large の知らせの道の MTU。ほかは 0。
    pub mtu: u32,
    /// data の番地（輪の写しの中）。
    pub data: usize,
    /// 次の記録の位置。
    pub next: u64,
}
impl Default for n_udp_ring_record {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_UDP_RING_RECORD_FIRST_BYTES: u32 = 96;
const _: () = assert!(core::mem::size_of::<n_udp_ring_record>() == 96);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, from) == 8);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, to) == 40);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, adapter) == 64);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, length) == 68);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, result) == 72);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, mtu) == 76);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, data) == 80);
const _: () = assert!(core::mem::offset_of!(n_udp_ring_record, next) == 88);
/// net_connect の経過。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_net_connect_info {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// つないだ宛先。
    pub peer: n_net_ip,
    /// 名前が引いた宛先の数。
    pub candidates: u32,
    /// 試した宛先の数。
    pub attempts: u32,
    /// 名前引きを始めた時（単調時計の ns）。
    pub lookup_start: u64,
    /// 名前引きが済んだか、最初の宛先を試した時。
    pub lookup_end: u64,
    /// 最初の宛先を試した時。
    pub connect_start: u64,
}
impl Default for n_net_connect_info {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_NET_CONNECT_INFO_FIRST_BYTES: u32 = 64;
const _: () = assert!(core::mem::size_of::<n_net_connect_info>() == 64);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, peer) == 8);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, candidates) == 32);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, attempts) == 36);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, lookup_start) == 40);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, lookup_end) == 48);
const _: () = assert!(core::mem::offset_of!(n_net_connect_info, connect_start) == 56);
unsafe extern "C" {
    /// text の住所を ip に読む。IPv4 は 10 進の四つの数（RFC 3986 の dec-octet、先頭の 0 は不可）、IPv6 は RFC 4291 の 2.2 の
    /// 形（:: の省略、末尾の IPv4）。範囲のある住所の後ろの "%" と adapter の id か名前は zone になる（RFC 4007 の 11。ほかの
    /// 住所の zone は捨てる）。住所の文字でなければ invalid。
    pub fn n_net_ip_parse(text: *const u8, text_bytes: usize, ip: *mut n_net_ip) -> n_result;
    /// ip を文字にして text に容量まで書き、全部の byte の数を返す。IPv6 は RFC 5952 の 4 の形、IPv4-mapped は 5 の混合の形、
    /// zone があれば "%" と id を付ける。family が any なら "*"。
    pub fn n_net_ip_format(ip: *const n_net_ip, text: *mut u8, text_capacity: usize) -> n_result;
    /// text の住所と port を endpoint に読む："a.b.c.d"、"a.b.c.d:port"、"[v6]"、"[v6]:port"、括弧の無い v6（port なし）。
    /// port が無ければ default_port。zone の "%25"（RFC 6874）も読む。
    pub fn n_net_endpoint_parse(text: *const u8, text_bytes: usize, default_port: u16, endpoint: *mut n_net_endpoint) -> n_result;
    /// endpoint を "a.b.c.d:port" か "[v6]:port" にして text に容量まで書き、全部の byte の数を返す。
    pub fn n_net_endpoint_format(endpoint: *const n_net_endpoint, text: *mut u8, text_capacity: usize) -> n_result;
    /// URL の host の形（括弧の付いた IPv6、zone の "%25"）が住所の文字なら ip に読む。住所の文字でなければ invalid。
    pub fn n_net_host_literal(host: *const u8, host_bytes: usize, ip: *mut n_net_ip) -> n_result;
    /// 二つの住所が同じか（family、住所、IPv6 の zone）。
    pub fn n_net_ip_equal(a: *const n_net_ip, b: *const n_net_ip) -> n_result;
    /// 全部 0 の住所か（0.0.0.0、::）。
    pub fn n_net_ip_is_unspecified(ip: *const n_net_ip) -> n_result;
    /// loopback か（127.0.0.0/8、::1）。
    pub fn n_net_ip_is_loopback(ip: *const n_net_ip) -> n_result;
    /// multicast か（224.0.0.0/4、ff00::/8）。
    pub fn n_net_ip_is_multicast(ip: *const n_net_ip) -> n_result;
    /// link-local か（IPv6 の fe80::/10、IPv4 の 169.254.0.0/16：RFC 3927）。
    pub fn n_net_ip_is_link_local(ip: *const n_net_ip) -> n_result;
    /// 宛先の住所の並び list を RFC 6724 の 6 の規則 1、2、3、5、6、8、9、10 の順に並べて sorted に容量まで書き、全部の数を
    /// 返す（規則 4 の home address と規則 7 の native transport は、この系に無い）。宛先ごとの送りの元は net_source が決める。
    pub fn n_net_sort_destinations(list: *const n_net_ip, list_count: usize, sorted: *mut n_net_ip, sorted_capacity: usize) -> n_result;
    /// adapter の一覧を容量まで書き、全部の数を返す。
    pub fn n_net_adapters(adapters: *mut n_net_adapter, adapters_capacity: usize, adapters_element_bytes: usize) -> n_result;
    /// adapter の数。adapter が無ければ not_found。
    pub fn n_net_adapter_stats(adapter: u32, stats: *mut n_net_stats) -> n_result;
    /// 住所の表を容量まで書き、全部の数を返す。
    pub fn n_net_addresses(addresses: *mut n_net_address, addresses_capacity: usize, addresses_element_bytes: usize) -> n_result;
    /// 経路の表（RA の既定の router を含む）を容量まで書き、全部の数を返す。
    pub fn n_net_routes(routes: *mut n_net_route, routes_capacity: usize, routes_element_bytes: usize) -> n_result;
    /// 近隣の表を容量まで書き、全部の数を返す。
    pub fn n_net_neighbors(neighbors: *mut n_net_neighbor, neighbors_capacity: usize, neighbors_element_bytes: usize) -> n_result;
    /// DNS の server の一覧を容量まで書き、全部の数を返す。
    pub fn n_net_dns_servers(servers: *mut n_net_dns_server, servers_capacity: usize, servers_element_bytes: usize) -> n_result;
    /// adapter、link、住所、経路、DNS の server のどれかが変わると受け取れる見張り。
    pub fn n_net_watch(result: *mut n_watch) -> n_result;
    /// destination へ送る adapter の id を返し、送りの元の住所を source に書く（RFC 6724 の 5）。経路が無ければ unreachable。
    pub fn n_net_source(destination: *const n_net_ip, flags: n_net_source_flags, source: *mut n_net_ip) -> n_result;
    /// adapter が使える状態（link が上がり、IPv4 の住所か link-local でない IPv6 の住所が preferred か deprecated にある）に
    /// なるまで待つ。loopback のほかに adapter が無ければ network_down。
    pub fn n_net_wait_up(until: u64) -> n_result;
    /// target の events のどれかが立つまで待ち、立った出来事を返す（closed はいつも見る）。cancel のどれかが receivable か
    /// closed になれば cancelled。
    pub fn n_net_wait(target: n_handle, events: n_event, until: u64, cancel: *const n_handle, cancel_count: usize) -> n_result;
    /// socket の local と remote の端。UDP と echo の remote は family が any。echo の local も any。
    pub fn n_net_endpoints(socket: n_handle, local: *mut n_net_endpoint, remote: *mut n_net_endpoint) -> n_result;
    /// UDP の socket を開く。local の family が any なら両方の family の全部の住所に、住所の bytes が 0 ならその family の
    /// 全部の住所に立つ。port 0 は空いた port を選ぶ（RFC 6056 の 3.3.1）。
    pub fn n_udp_open(local: *const n_net_endpoint, result: *mut n_udp) -> n_result;
    /// socket の組の一つ目を local に開く：組は一つの local に CPU ごとの socket を立て、着いた datagram を一つへ届ける
    /// （幾つもの CPU で受ける QUIC の server）。cpu はこの socket が受ける CPU（CPU の数は cpu_info の online）。
    pub fn n_udp_group_open(local: *const n_net_endpoint, cpu: u32, result: *mut n_udp) -> n_result;
    /// member の組に、cpu で受ける socket を足す。組の中で cpu が重なれば address_in_use。
    pub fn n_udp_group_add(member: n_udp, cpu: u32, result: *mut n_udp) -> n_result;
    /// data を一つの datagram として to へ送り、送った byte の数を返す。送りの量が上限なら not_ready。
    pub fn n_udp_send(udp: n_udp, to: *const n_net_endpoint, data: *const u8, data_count: usize) -> n_result;
    /// 一つ受けて data に容量まで書き、受けた datagram の長さを返す。received に元、宛先、adapter を書く。送った datagram への
    /// 誤りの知らせは、received を書いてその結果コード（received の result と同じ）で失敗する：data は知らせが含めた元の
    /// data で、socket はそのまま使える。知らせは偽れ、前に同じ port を使った者への遅れた知らせもありうるので、data で
    /// 自分が送った datagram かを確かめてから使う。
    pub fn n_udp_receive(udp: n_udp, data: *mut u8, data_capacity: usize, received: *mut n_udp_received) -> n_result;
    /// udp_receive を until まで待つ。
    pub fn n_udp_receive_until(udp: n_udp, data: *mut u8, data_capacity: usize, received: *mut n_udp_received, until: u64, cancel: *const n_handle, cancel_count: usize) -> n_result;
    /// multicast の群 group に adapter で入る（enter が真）か出る（IPv4 は IGMPv3、IPv6 は MLDv2）。群の family が socket の
    /// local と違えば invalid。IPv4 の 224.0.0.1 は入らなくても受ける。
    pub fn n_udp_join(udp: n_udp, group: *const n_net_ip, adapter: u32, enter: u8) -> n_result;
    /// remote へ <SYN> を出して戻る。local が無ければ送りの元の住所と空いた port を核が選ぶ。接続が立つと sendable、
    /// 立たなければ closed と receivable が立ち、tcp_result がわけを返す。
    pub fn n_tcp_connect(remote: *const n_net_endpoint, local: *const n_net_endpoint, result: *mut n_tcp) -> n_result;
    /// remote へつなぎ、立つまで待つ。立たなければ socket を閉じてわけを返す。
    pub fn n_tcp_connect_until(remote: *const n_net_endpoint, local: *const n_net_endpoint, until: u64, cancel: *const n_handle, cancel_count: usize, result: *mut n_tcp) -> n_result;
    /// 接続の終わりのわけ。立っているか順に閉じたなら成功、握手の途中なら not_ready（sendable か closed を待つ）、
    /// 終わっていればわけ（connection_refused、connection_reset、timeout、unreachable、address_in_use ほか）。
    pub fn n_tcp_result(tcp: n_tcp) -> n_result;
    /// local に listener を開く。backlog 0 は既定。local の port が 0 なら核が空いた port（1024〜65535）を選び、net_endpoints
    /// の local で読める。
    pub fn n_tcp_listen(local: *const n_net_endpoint, backlog: u32, result: *mut n_tcp) -> n_result;
    /// 立った接続を一つ受け、相手の端を remote に書く。
    pub fn n_tcp_accept(listener: n_tcp, remote: *mut n_net_endpoint, result: *mut n_tcp) -> n_result;
    /// tcp_accept を until まで待つ。
    pub fn n_tcp_accept_until(listener: n_tcp, remote: *mut n_net_endpoint, until: u64, cancel: *const n_handle, cancel_count: usize, result: *mut n_tcp) -> n_result;
    /// data の先頭を送りの輪に入れ、入れた byte の数を返す（相手が受けた印ではない）。輪に空きが無ければ not_ready。
    pub fn n_tcp_send(tcp: n_tcp, data: *const u8, data_count: usize, flags: n_tcp_send_flags) -> n_result;
    /// tcp_send を until まで待つ。
    pub fn n_tcp_send_until(tcp: n_tcp, data: *const u8, data_count: usize, flags: n_tcp_send_flags, until: u64, cancel: *const n_handle, cancel_count: usize) -> n_result;
    /// 受けたバイトを data に容量まで写し、写した byte の数を返す。0 は相手が送り終えた（FIN）。
    pub fn n_tcp_receive(tcp: n_tcp, data: *mut u8, data_capacity: usize) -> n_result;
    /// tcp_receive を until まで待つ。
    pub fn n_tcp_receive_until(tcp: n_tcp, data: *mut u8, data_capacity: usize, until: u64, cancel: *const n_handle, cancel_count: usize) -> n_result;
    /// 送りの輪の後に FIN を送る（RFC 9293 の CLOSE）。受けは相手が終えるまで続く。
    pub fn n_tcp_finish(tcp: n_tcp) -> n_result;
    /// RST を送って終える（RFC 9293 の ABORT）。
    pub fn n_tcp_abort(tcp: n_tcp) -> n_result;
    /// 接続の今を status に書く。
    pub fn n_tcp_get_status(tcp: n_tcp, status: *mut n_tcp_status) -> n_result;
    /// 選びを set にし（無ければ変えない）、前の選びを was に書く。
    pub fn n_tcp_configure(tcp: n_tcp, set: *const n_tcp_options, was: *mut n_tcp_options) -> n_result;
    /// family の echo の socket を開く。
    pub fn n_echo_open(family: n_net_family, result: *mut n_echo) -> n_result;
    /// peer へ sequence の echo を data を付けて送る。hop_limit 0 は既定。
    pub fn n_echo_send(echo: n_echo, peer: *const n_net_ip, sequence: u16, hop_limit: u8, data: *const u8, data_count: usize) -> n_result;
    /// 答えを一つ受けて data に容量まで書き、答えの data の長さを返す。reply に元と sequence と hop_limit を書く。
    pub fn n_echo_receive(echo: n_echo, data: *mut u8, data_capacity: usize, reply: *mut n_echo_reply) -> n_result;
    /// peer へ echo を一つ送って答えを待ち、往復の ns を返す（data は 56 byte、hop_limit 0 は既定）。
    pub fn n_net_ping(peer: *const n_net_ip, sequence: u16, hop_limit: u8, until: u64, cancel: *const n_handle, cancel_count: usize, result: *mut u64) -> n_result;
    /// TCP の接続か UDP の socket の受けの輪を読むだけに写し、ring に書く。bytes は輪の大きさの求め（0 は今の受けの輪の
    /// 上限。頁に切り上げ、4 GiB まで）。二度目は同じ輪。socket を閉じると核は写しを取り上げるので、閉じる前に
    /// net_ring_unmap する。
    pub fn n_net_ring_map(socket: n_handle, bytes: u64, ring: *mut n_net_ring) -> n_result;
    /// 写しを外す（socket を閉じた後の取り上げの後でもよい）。
    pub fn n_net_ring_unmap(ring: *const n_net_ring) -> n_result;
    /// position まで読んだと核へ返し、position から読める byte の数を返す。読めるものが無ければ not_ready（position は
    /// 受け取った）。相手が送り終えて全部読んだなら 0。consumed より前か produced より先の位置は invalid。
    pub fn n_tcp_ring_consumed(tcp: n_tcp, position: u64, result: *mut u64) -> n_result;
    /// position（記録の境）まで読んだと核へ返し、position から読める記録の byte の数を返す。読めるものが無ければ
    /// not_ready（position は受け取った）。
    pub fn n_udp_ring_consumed(udp: n_udp, position: u64, result: *mut u64) -> n_result;
    /// UDP の写した輪の位置 position（記録の境）の記録を record に書く。
    pub fn n_udp_ring_read(ring: *const n_net_ring, position: u64, record: *mut n_udp_ring_record) -> n_result;
    /// 名前か住所の文字 host へ port でつなぐ（RFC 8305 の Happy Eyeballs）：A と AAAA を並行して問い、AAAA が先に来ればすぐ、
    /// A が先なら 50 ms だけ AAAA を待ってから、RFC 6724 の順に二つの family を交互に、250 ms ごとに次の宛先を同時に試し、
    /// 先に立った接続を返す。立たなかった宛先は待たずに次へ進む。info に経過を書く。
    pub fn n_net_connect(host: *const u8, host_bytes: usize, port: u16, until: u64, cancel: *const n_handle, cancel_count: usize, info: *mut n_net_connect_info, result: *mut n_tcp) -> n_result;
}

// ---- packages ----

/// 範囲。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_packages_scope(pub u32);
impl n_packages_scope {
    /// 呼ぶ側の利用者の世代。
    pub const USER: n_packages_scope = n_packages_scope(1);
    /// マシンの世代（変えるのは管理者の級以上）。
    pub const MACHINE: n_packages_scope = n_packages_scope(2);
}
pub const N_PACKAGES_SCOPE_USER: n_packages_scope = n_packages_scope::USER;
pub const N_PACKAGES_SCOPE_MACHINE: n_packages_scope = n_packages_scope::MACHINE;
/// 要求の選択。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_packages_options(pub u32);
impl n_packages_options {
    /// 導入：起動の入口を開始メニューに置く。
    pub const MENU: n_packages_options = n_packages_options(1 << 0);
    /// 導入：起動の入口をデスクトップに置く。
    pub const DESKTOP: n_packages_options = n_packages_options(1 << 1);
    /// 削除：アプリのデータのフォルダーを残す。
    pub const KEEP_DATA: n_packages_options = n_packages_options(1 << 2);
    /// 修理：アプリのデータのフォルダーを消して初めの状態に戻す。
    pub const RESET_DATA: n_packages_options = n_packages_options(1 << 3);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_packages_options = n_packages_options(15);
    pub const fn contains(self, other: n_packages_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_packages_options {
    type Output = n_packages_options;
    fn bitor(self, o: n_packages_options) -> n_packages_options {
        n_packages_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_packages_options {
    type Output = n_packages_options;
    fn bitand(self, o: n_packages_options) -> n_packages_options {
        n_packages_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_packages_options {
    fn bitor_assign(&mut self, o: n_packages_options) {
        self.0 |= o.0;
    }
}
pub const N_PACKAGES_OPTIONS_MENU: n_packages_options = n_packages_options::MENU;
pub const N_PACKAGES_OPTIONS_DESKTOP: n_packages_options = n_packages_options::DESKTOP;
pub const N_PACKAGES_OPTIONS_KEEP_DATA: n_packages_options = n_packages_options::KEEP_DATA;
pub const N_PACKAGES_OPTIONS_RESET_DATA: n_packages_options = n_packages_options::RESET_DATA;
/// 記録の旗（package、installed、generation、file の記録）。entry の記録の flags は起動の入口の旗で、別の意味。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_package_marks(pub u32);
impl n_package_marks {
    /// 呼ぶ側の利用者の範囲（入っている範囲、入れられる範囲、入れられない範囲）。
    pub const USER: n_package_marks = n_package_marks(1 << 0);
    /// マシンの範囲。
    pub const MACHINE: n_package_marks = n_package_marks(1 << 1);
    /// OS の印を持つ。
    pub const OS: n_package_marks = n_package_marks(1 << 4);
    /// 発行者を確かめられない。
    pub const UNVERIFIED: n_package_marks = n_package_marks(1 << 5);
    /// generation：その範囲の今の世代。
    pub const CURRENT: n_package_marks = n_package_marks(1 << 6);
    /// generation：次の起動を待つ世代。
    pub const PENDING: n_package_marks = n_package_marks(1 << 7);
    /// file：添えたパッケージのファイルから中身を入れ替えた。
    pub const REPAIRED: n_package_marks = n_package_marks(1 << 8);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_package_marks = n_package_marks(499);
    pub const fn contains(self, other: n_package_marks) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_package_marks {
    type Output = n_package_marks;
    fn bitor(self, o: n_package_marks) -> n_package_marks {
        n_package_marks(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_package_marks {
    type Output = n_package_marks;
    fn bitand(self, o: n_package_marks) -> n_package_marks {
        n_package_marks(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_package_marks {
    fn bitor_assign(&mut self, o: n_package_marks) {
        self.0 |= o.0;
    }
}
pub const N_PACKAGE_MARKS_USER: n_package_marks = n_package_marks::USER;
pub const N_PACKAGE_MARKS_MACHINE: n_package_marks = n_package_marks::MACHINE;
pub const N_PACKAGE_MARKS_OS: n_package_marks = n_package_marks::OS;
pub const N_PACKAGE_MARKS_UNVERIFIED: n_package_marks = n_package_marks::UNVERIFIED;
pub const N_PACKAGE_MARKS_CURRENT: n_package_marks = n_package_marks::CURRENT;
pub const N_PACKAGE_MARKS_PENDING: n_package_marks = n_package_marks::PENDING;
pub const N_PACKAGE_MARKS_REPAIRED: n_package_marks = n_package_marks::REPAIRED;
/// 答えの種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_packages_reply_kind(pub u32);
impl n_packages_reply_kind {
    /// 要求の答え。result が結果。
    pub const DONE: n_packages_reply_kind = n_packages_reply_kind(1);
    /// 導入の途中：done と total が書いた byte と書く全部。
    pub const PROGRESS: n_packages_reply_kind = n_packages_reply_kind(2);
    /// 見張り：世代が変わった。記録は無い。
    pub const CHANGED: n_packages_reply_kind = n_packages_reply_kind(3);
}
pub const N_PACKAGES_REPLY_KIND_DONE: n_packages_reply_kind = n_packages_reply_kind::DONE;
pub const N_PACKAGES_REPLY_KIND_PROGRESS: n_packages_reply_kind = n_packages_reply_kind::PROGRESS;
pub const N_PACKAGES_REPLY_KIND_CHANGED: n_packages_reply_kind = n_packages_reply_kind::CHANGED;
/// 記録の種類と、文字の欄（first〜fourth）と数の欄の意味。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_package_record_kind(pub u32);
impl n_package_record_kind {
    /// パッケージ。文字はアプリの身元、表示名、表示する版、フォルダーの名前。number は増えるだけの版の番号、size は
    /// ファイルの大きさの合計、hash は宣言の SHA-256。
    pub const PACKAGE: n_package_record_kind = n_package_record_kind(1);
    /// 調べたパッケージと同じアプリの身元ですでに入っているパッケージ。欄は package と同じ。
    pub const INSTALLED: n_package_record_kind = n_package_record_kind(2);
    /// 起動の入口。文字は表示名と、走らせるもののパッケージの中の相対のパス。
    pub const ENTRY: n_package_record_kind = n_package_record_kind(3);
    /// 求める権限。文字は名前（execute は実行できる記憶を新しく作る権利）。
    pub const PERMISSION: n_package_record_kind = n_package_record_kind(4);
    /// 重なり。number は package_conflict、文字は重なった名前、相手のアプリの身元、利用者に見せる文。
    pub const CONFLICT: n_package_record_kind = n_package_record_kind(5);
    /// ハッシュの合わないファイル。文字はパッケージの中の相対のパス、hash と size は宣言の値。
    pub const FILE: n_package_record_kind = n_package_record_kind(6);
    /// 世代。number は範囲の中の世代の番号、hash は世代の文書。
    pub const GENERATION: n_package_record_kind = n_package_record_kind(7);
    /// 古い版のファイルを使っているアプリ。number はアプリの番号、文字はファイルのパッケージのアプリの身元と表示名。
    pub const APP: n_package_record_kind = n_package_record_kind(8);
    /// 入れられない理由。文字は利用者に見せる文。
    pub const PROBLEM: n_package_record_kind = n_package_record_kind(9);
}
pub const N_PACKAGE_RECORD_KIND_PACKAGE: n_package_record_kind = n_package_record_kind::PACKAGE;
pub const N_PACKAGE_RECORD_KIND_INSTALLED: n_package_record_kind = n_package_record_kind::INSTALLED;
pub const N_PACKAGE_RECORD_KIND_ENTRY: n_package_record_kind = n_package_record_kind::ENTRY;
pub const N_PACKAGE_RECORD_KIND_PERMISSION: n_package_record_kind = n_package_record_kind::PERMISSION;
pub const N_PACKAGE_RECORD_KIND_CONFLICT: n_package_record_kind = n_package_record_kind::CONFLICT;
pub const N_PACKAGE_RECORD_KIND_FILE: n_package_record_kind = n_package_record_kind::FILE;
pub const N_PACKAGE_RECORD_KIND_GENERATION: n_package_record_kind = n_package_record_kind::GENERATION;
pub const N_PACKAGE_RECORD_KIND_APP: n_package_record_kind = n_package_record_kind::APP;
pub const N_PACKAGE_RECORD_KIND_PROBLEM: n_package_record_kind = n_package_record_kind::PROBLEM;
/// 重なり（導入すれば断る宣言）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_package_conflict(pub u32);
impl n_package_conflict {
    /// nocturne. で始まるアプリの身元か、ほかの範囲に入っている同じ身元。
    pub const IDENTITY: n_package_conflict = n_package_conflict(1);
    /// 同じ土台のフォルダーの名前。
    pub const FOLDER: n_package_conflict = n_package_conflict(2);
    /// 公開するライブラリーの契約の名前と major。
    pub const LIBRARY: n_package_conflict = n_package_conflict(3);
    /// 呼び出し元の区画の中の実装の、拡張ポイントと鍵。
    pub const IMPLEMENTATION: n_package_conflict = n_package_conflict(4);
    /// サービスの名前。
    pub const SERVICE: n_package_conflict = n_package_conflict(5);
    /// 同じ範囲のコマンドの名前。
    pub const COMMAND: n_package_conflict = n_package_conflict(6);
    /// OS の印を求めた。
    pub const OS: n_package_conflict = n_package_conflict(7);
    /// システムのケイパビリティを求めた。
    pub const CAPABILITY: n_package_conflict = n_package_conflict(8);
}
pub const N_PACKAGE_CONFLICT_IDENTITY: n_package_conflict = n_package_conflict::IDENTITY;
pub const N_PACKAGE_CONFLICT_FOLDER: n_package_conflict = n_package_conflict::FOLDER;
pub const N_PACKAGE_CONFLICT_LIBRARY: n_package_conflict = n_package_conflict::LIBRARY;
pub const N_PACKAGE_CONFLICT_IMPLEMENTATION: n_package_conflict = n_package_conflict::IMPLEMENTATION;
pub const N_PACKAGE_CONFLICT_SERVICE: n_package_conflict = n_package_conflict::SERVICE;
pub const N_PACKAGE_CONFLICT_COMMAND: n_package_conflict = n_package_conflict::COMMAND;
pub const N_PACKAGE_CONFLICT_OS: n_package_conflict = n_package_conflict::OS;
pub const N_PACKAGE_CONFLICT_CAPABILITY: n_package_conflict = n_package_conflict::CAPABILITY;
/// 答えの頭。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_packages_answer_info {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 0 か負の結果コード。失敗の答えも理由の記録（conflict、file、problem）を持ちうる。導入の結果が restart なら、世代は
    /// 入り、次の起動で効く。
    pub result: i64,
    pub kind: n_packages_reply_kind,
    pub reserved_pad: u32,
    pub done: u64,
    pub total: u64,
    /// 記録の数。
    pub count: u64,
}
impl Default for n_packages_answer_info {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PACKAGES_ANSWER_INFO_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_packages_answer_info>() == 48);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, result) == 8);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, kind) == 16);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, reserved_pad) == 20);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, done) == 24);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, total) == 32);
const _: () = assert!(core::mem::offset_of!(n_packages_answer_info, count) == 40);
/// 答えの一つの記録。文字は無ければ空。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_package_record {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub kind: n_package_record_kind,
    /// package_marks（entry の記録は起動の入口の旗）。
    pub flags: u32,
    pub number: u64,
    pub size: u64,
    /// SHA-256。
    pub hash: [u8; 32],
    pub first: *const u8,
    pub first_bytes: u64,
    pub second: *const u8,
    pub second_bytes: u64,
    pub third: *const u8,
    pub third_bytes: u64,
    pub fourth: *const u8,
    pub fourth_bytes: u64,
}
impl Default for n_package_record {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PACKAGE_RECORD_FIRST_BYTES: u32 = 128;
const _: () = assert!(core::mem::size_of::<n_package_record>() == 128);
const _: () = assert!(core::mem::offset_of!(n_package_record, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_package_record, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_package_record, kind) == 8);
const _: () = assert!(core::mem::offset_of!(n_package_record, flags) == 12);
const _: () = assert!(core::mem::offset_of!(n_package_record, number) == 16);
const _: () = assert!(core::mem::offset_of!(n_package_record, size) == 24);
const _: () = assert!(core::mem::offset_of!(n_package_record, hash) == 32);
const _: () = assert!(core::mem::offset_of!(n_package_record, first) == 64);
const _: () = assert!(core::mem::offset_of!(n_package_record, second) == 80);
const _: () = assert!(core::mem::offset_of!(n_package_record, third) == 96);
const _: () = assert!(core::mem::offset_of!(n_package_record, fourth) == 112);
/// サービスの答えの一通。
#[repr(C)]
pub struct n_packages_answer {
    _opaque: [u8; 0],
}
/// 何通も答える要求（導入と見張り）。チャネル（packages_call_channel）を receivable と closed で待ち、packages_call_take で
/// 一通ずつ取るので、待つ間も窓は応答する。閉じると終わっていない導入は取り消される。
#[repr(C)]
pub struct n_packages_call {
    _opaque: [u8; 0],
}
unsafe extern "C" {
    pub fn n_packages_answer_head(answer: *mut n_packages_answer, info: *mut n_packages_answer_info) -> n_result;
    pub fn n_packages_answer_record(answer: *mut n_packages_answer, index: usize, record: *mut n_package_record) -> n_result;
    pub fn n_packages_answer_release(answer: *mut n_packages_answer);
    /// パッケージのファイル（.NPKG を読むために開いたもの）を調べる。答えは package 一つ、entry、permission、installed、
    /// conflict、problem。宣言を読めなければ答えの result が corrupt で、記録は problem。
    pub fn n_packages_inspect(package: n_document, result: *mut *mut n_packages_answer) -> n_result;
    /// マシンと呼ぶ側の利用者の世代のパッケージ（記録は package）。
    pub fn n_packages_list(result: *mut *mut n_packages_answer) -> n_result;
    /// マシンと呼ぶ側の利用者の世代の一覧（記録は generation を範囲ごとに新しい順に）。
    pub fn n_packages_generations(result: *mut *mut n_packages_answer) -> n_result;
    /// 今の世代に無いファイルを使っているアプリのうち、呼ぶ側の身元が届くもの（記録は app）。
    pub fn n_packages_stale(result: *mut *mut n_packages_answer) -> n_result;
    /// アプリの身元 identity のパッケージのファイルを照合し、合わないものと欠けたものを示す（記録は file）。package（0 個か
    /// 1 個）を添えれば、同じハッシュのファイルの中身をそこから入れ替える。選択は reset_data だけ。
    pub fn n_packages_repair(identity: *const u8, identity_bytes: usize, scope: n_packages_scope, options: n_packages_options, package: *const n_document, package_count: usize, result: *mut *mut n_packages_answer) -> n_result;
    /// アプリの身元 identity のパッケージを消す。選択は keep_data だけ。OS の印のパッケージは消せない（答えが denied）。
    pub fn n_packages_remove(identity: *const u8, identity_bytes: usize, scope: n_packages_scope, options: n_packages_options, result: *mut *mut n_packages_answer) -> n_result;
    /// scope の、残した世代の番号 generation へ切り替える。
    pub fn n_packages_switch(scope: n_packages_scope, generation: u64, result: *mut *mut n_packages_answer) -> n_result;
    /// 導入を始める。答えは progress を何通か、最後に done。選択は menu と desktop。
    pub fn n_packages_install(package: n_document, scope: n_packages_scope, options: n_packages_options, result: *mut *mut n_packages_call) -> n_result;
    /// 世代の見張りを始める。最初の答えは done、その後は世代が変わるたびに changed。
    pub fn n_packages_watch(result: *mut *mut n_packages_call) -> n_result;
    /// 答えを待つチャネル。呼び出しが持ち、閉じない。
    pub fn n_packages_call_channel(call: *mut n_packages_call) -> n_channel;
    /// 来ている答えを一通取る。無ければ not_ready、サービスが閉じれば closed。
    pub fn n_packages_call_take(call: *mut n_packages_call, result: *mut *mut n_packages_answer) -> n_result;
    /// 導入の取り消しを送って、すぐに戻る。答えは packages_call_take で取る done で、result は cancelled か、取り消しより先に
    /// 終わった結果。done を取った後は何もしない。
    pub fn n_packages_call_cancel(call: *mut n_packages_call) -> n_result;
    pub fn n_packages_call_close(call: *mut n_packages_call);
}

// ---- parallel ----

/// 計測を分ける段。work の単位は段ごとに、訪ねた（試みた）node と box、候補の画素、入力の byte で、出来上がった出力の数
/// ではない。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_parallel_stage(pub u32);
impl n_parallel_stage {
    pub const GENERIC: n_parallel_stage = n_parallel_stage(0);
    pub const STYLE: n_parallel_stage = n_parallel_stage(1);
    pub const INTRINSIC: n_parallel_stage = n_parallel_stage(2);
    pub const LAYOUT: n_parallel_stage = n_parallel_stage(3);
    pub const RASTER: n_parallel_stage = n_parallel_stage(4);
    pub const IMAGE_DECODE: n_parallel_stage = n_parallel_stage(5);
    pub const IMAGE_CONVERT: n_parallel_stage = n_parallel_stage(6);
    pub const IMAGE_SCALE: n_parallel_stage = n_parallel_stage(7);
    pub const CSS_PARSE: n_parallel_stage = n_parallel_stage(8);
}
pub const N_PARALLEL_STAGE_GENERIC: n_parallel_stage = n_parallel_stage::GENERIC;
pub const N_PARALLEL_STAGE_STYLE: n_parallel_stage = n_parallel_stage::STYLE;
pub const N_PARALLEL_STAGE_INTRINSIC: n_parallel_stage = n_parallel_stage::INTRINSIC;
pub const N_PARALLEL_STAGE_LAYOUT: n_parallel_stage = n_parallel_stage::LAYOUT;
pub const N_PARALLEL_STAGE_RASTER: n_parallel_stage = n_parallel_stage::RASTER;
pub const N_PARALLEL_STAGE_IMAGE_DECODE: n_parallel_stage = n_parallel_stage::IMAGE_DECODE;
pub const N_PARALLEL_STAGE_IMAGE_CONVERT: n_parallel_stage = n_parallel_stage::IMAGE_CONVERT;
pub const N_PARALLEL_STAGE_IMAGE_SCALE: n_parallel_stage = n_parallel_stage::IMAGE_SCALE;
pub const N_PARALLEL_STAGE_CSS_PARSE: n_parallel_stage = n_parallel_stage::CSS_PARSE;
/// 段の計測の累積。worker の時間は含みの経過時間で、CPU の時間ではない。sampled_cpus と sampled_helper_cpus は標本で見た
/// 走りの CPU の数（全体と助け手）で、移る仕事は標本に出ない CPU も使いうる。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_parallel_stats {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub batches: u64,
    pub items: u64,
    pub helper_items: u64,
    pub work: u64,
    pub helper_work: u64,
    pub wall_ms: u64,
    pub worker_ms: u64,
    pub helper_ms: u64,
    pub sampled_cpus: u64,
    pub sampled_helper_cpus: u64,
}
impl Default for n_parallel_stats {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PARALLEL_STATS_FIRST_BYTES: u32 = 88;
const _: () = assert!(core::mem::size_of::<n_parallel_stats>() == 88);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, batches) == 8);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, items) == 16);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, helper_items) == 24);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, work) == 32);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, helper_work) == 40);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, wall_ms) == 48);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, worker_ms) == 56);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, helper_ms) == 64);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, sampled_cpus) == 72);
const _: () = assert!(core::mem::offset_of!(n_parallel_stats, sampled_helper_cpus) == 80);
/// 仕事の一つ。index は 0 から count − 1。助け手のスレッドからも呼ばれ、普通に戻る（スレッドを終えず、配りの外へ跳ばない。
/// 取り消しと失敗は記録して、戻った後に呼ぶ側が片付ける）。
pub type n_parallel_job = unsafe extern "C" fn(usize, *mut core::ffi::c_void);
/// 呼ぶ側のスレッドで、仕事の合間に呼ばれる（UI の世話）。
pub type n_parallel_service = unsafe extern "C" fn(*mut core::ffi::c_void);
unsafe extern "C" {
    /// count 個の仕事を配り、全部済むまで待つ。助け手に配った時は真。並列の仕事の中から呼べば、その場で順に走らせる。
    pub fn n_parallel_for(stage: n_parallel_stage, count: usize, job: n_parallel_job, context: *mut core::ffi::c_void, service: Option<n_parallel_service>, service_context: *mut core::ffi::c_void) -> n_result;
    /// 重い仕事一つを助け手に走らせ、その間、呼ぶ側は service で UI の世話をする。入れ子では同じスレッドで走らせる。
    pub fn n_parallel_call(stage: n_parallel_stage, job: n_parallel_job, context: *mut core::ffi::c_void, service: Option<n_parallel_service>, service_context: *mut core::ffi::c_void) -> n_result;
    /// 段の計測を入れるか。
    pub fn n_parallel_profile_enable(enabled: u8) -> n_result;
    /// 段の計測の累積を stats に書く。並列の仕事の中からは not_ready。
    pub fn n_parallel_stage_stats(stage: n_parallel_stage, stats: *mut n_parallel_stats) -> n_result;
    /// 段の名前を name にコピーし、全部の byte の数を返す。
    pub fn n_parallel_stage_name(stage: n_parallel_stage, name: *mut u8, name_capacity: usize) -> n_result;
    /// 計測が入っていれば、走っている仕事の段 stage に units の work を足す。
    pub fn n_parallel_record_work(stage: n_parallel_stage, units: u64) -> n_result;
    /// 呼んだスレッドが並列の仕事の中か。
    pub fn n_parallel_active() -> u8;
    /// 走っている仕事の受け手の番号：0 は呼ぶ側、1 から N は助け手。
    pub fn n_parallel_worker_index() -> u32;
    /// 助け手に配った仕事の数の累積。
    pub fn n_parallel_jobs() -> u64;
    /// 助け手を使うか（使わなければ呼ぶ側が順に走らせる。同じ仕事を順の道と比べる診断のため）。
    pub fn n_parallel_enable(enabled: u8) -> n_result;
    /// 助け手のスレッドを止めて片付ける。次の配りで作り直す。
    pub fn n_parallel_shutdown();
}

// ---- path ----

unsafe extern "C" {
    /// パスが完全か："C:\…"、"\…"、"/…"。"C:" と "C:a" は "a" と同じく今のフォルダーの中。
    pub fn n_path_is_complete(path: *const u8, path_bytes: usize) -> n_result;
    /// name を folder（完全なパス。そうでなければ根）の中で取り、"." と ".." を解いた "C:\a\b" の形を path にコピーし、全部の
    /// byte の数を返す。完全な name はそれだけで決まる。
    pub fn n_path_join(folder: *const u8, folder_bytes: usize, name: *const u8, name_bytes: usize, path: *mut u8, path_capacity: usize) -> n_result;
    /// 利用者が打った名前の完全なパス：今のフォルダーの中の path_join。
    pub fn n_path_complete(name: *const u8, name_bytes: usize, path: *mut u8, path_capacity: usize) -> n_result;
    /// パスの最後の名前の始まりの byte の位置（根では path の長さ）。
    pub fn n_path_name(path: *const u8, path_bytes: usize) -> n_result;
    /// file: の URL が名指す完全なパス："file:///C:/Users/User/a%20b.html" は C:\Users\User\a b.html、ドライブの無いパス
    /// （"file:///Users/User"）も C: の上、"file://localhost/" は "file:///"。query と fragment はパスに入らない。url が
    /// パスの file: の URL でなければ invalid。
    pub fn n_path_from_url(url: *const u8, url_bytes: usize, path: *mut u8, path_capacity: usize) -> n_result;
    /// パスを完全にしてから（path_join）、その file: の URL を url にコピーする。
    pub fn n_path_to_url(path: *const u8, path_bytes: usize, url: *mut u8, url_capacity: usize) -> n_result;
    /// このアプリの今のフォルダー（完全なパス）。
    pub fn n_folder(path: *mut u8, path_capacity: usize) -> n_result;
    /// 今のフォルダーを変える。フォルダーでなければ not_folder。
    pub fn n_folder_set(name: *const u8, name_bytes: usize) -> n_result;
    /// このプロセスの利用者のフォルダー。身元から accounts が引き、一度引けば変わらない。システムの身元には無く "C:\"。
    pub fn n_user_folder(path: *mut u8, path_capacity: usize) -> n_result;
    /// このプロセスの一時のフォルダー（利用者のフォルダーの AppData\Temp。システムの身元には無く "C:\"）。
    pub fn n_temp_folder(path: *mut u8, path_capacity: usize) -> n_result;
    /// TLS の検証が信じるルート証明書を置くシステムのフォルダー（中の文書は PEM か DER の証明書）。
    pub fn n_certificates_folder(path: *mut u8, path_capacity: usize) -> n_result;
    /// このアプリのデータのフォルダー <利用者のフォルダー>\AppData\<アプリの身元> を、無ければ作って path にコピーする。アプリの
    /// 身元を持たない登録されていないプログラムは not_found で、データは親が渡したフォルダーか利用者が選んだ文書に置く。
    pub fn n_app_data_folder(path: *mut u8, path_capacity: usize) -> n_result;
    /// このアプリが走らせているプログラムの文書の完全なパス。
    pub fn n_program_path(path: *mut u8, path_capacity: usize) -> n_result;
}

// ---- program ----

/// 台帳の行の旗。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_program_flags(pub u32);
impl n_program_flags {
    /// 開始メニューに出す。
    pub const MENU: n_program_flags = n_program_flags(1 << 0);
    /// デスクトップにアイコンを出す。
    pub const DESKTOP: n_program_flags = n_program_flags(1 << 1);
    /// 入力方式のエンジン（設定の「入力方式」の一覧に出る）。
    pub const INPUT_METHOD: n_program_flags = n_program_flags(1 << 2);
    /// OS の印のパッケージの入口：利用者は消せない。
    pub const OS: n_program_flags = n_program_flags(1 << 3);
    /// 呼ぶ側の利用者の世代のパッケージの入口（無ければマシンの世代）。
    pub const USER: n_program_flags = n_program_flags(1 << 4);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_program_flags = n_program_flags(31);
    pub const fn contains(self, other: n_program_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_program_flags {
    type Output = n_program_flags;
    fn bitor(self, o: n_program_flags) -> n_program_flags {
        n_program_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_program_flags {
    type Output = n_program_flags;
    fn bitand(self, o: n_program_flags) -> n_program_flags {
        n_program_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_program_flags {
    fn bitor_assign(&mut self, o: n_program_flags) {
        self.0 |= o.0;
    }
}
pub const N_PROGRAM_FLAGS_MENU: n_program_flags = n_program_flags::MENU;
pub const N_PROGRAM_FLAGS_DESKTOP: n_program_flags = n_program_flags::DESKTOP;
pub const N_PROGRAM_FLAGS_INPUT_METHOD: n_program_flags = n_program_flags::INPUT_METHOD;
pub const N_PROGRAM_FLAGS_OS: n_program_flags = n_program_flags::OS;
pub const N_PROGRAM_FLAGS_USER: n_program_flags = n_program_flags::USER;
/// 台帳の一つのプログラム。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_program {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 台帳の番号：このプロセスの間、同じアプリの身元と入口に同じ値。入口を持たない登録されたプログラム（サービスと
    /// ヘルパー）は 0 で、名前はファイルの名前。
    pub id: u32,
    pub flags: n_program_flags,
    /// 今の言語の表示名。
    pub name: *const u8,
    pub name_bytes: u64,
    /// 起動の入口の走らせるものの、ビューの中のパス。
    pub path: *const u8,
    pub path_bytes: u64,
    /// 起動の入口のアイコンのファイルの、ビューの中のパス。無ければ空。
    pub icon: *const u8,
    pub icon_bytes: u64,
    /// アプリの身元。
    pub identity: *const u8,
    pub identity_bytes: u64,
    /// 宣言がパスの後ろに渡す引数を、それぞれ 0 の byte で終えて並べたもの。
    pub arguments: *const u8,
    pub arguments_count: u64,
    pub argument_count: u32,
    pub reserved_tail: u32,
}
impl Default for n_program {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PROGRAM_FIRST_BYTES: u32 = 104;
const _: () = assert!(core::mem::size_of::<n_program>() == 104);
const _: () = assert!(core::mem::offset_of!(n_program, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_program, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_program, id) == 8);
const _: () = assert!(core::mem::offset_of!(n_program, flags) == 12);
const _: () = assert!(core::mem::offset_of!(n_program, name) == 16);
const _: () = assert!(core::mem::offset_of!(n_program, path) == 32);
const _: () = assert!(core::mem::offset_of!(n_program, icon) == 48);
const _: () = assert!(core::mem::offset_of!(n_program, identity) == 64);
const _: () = assert!(core::mem::offset_of!(n_program, arguments) == 80);
const _: () = assert!(core::mem::offset_of!(n_program, argument_count) == 96);
const _: () = assert!(core::mem::offset_of!(n_program, reserved_tail) == 100);
/// 文書の種類の組：種類（小文字の拡張子で点なし。"*" はどの種類も）と、それを開けるプログラム。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_program_claim {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub id: u32,
    /// その種類を呼ぶ側の利用者が今開くプログラムの番号。
    pub current: u32,
    pub type_: *const u8,
    pub type_bytes: u64,
}
impl Default for n_program_claim {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PROGRAM_CLAIM_FIRST_BYTES: u32 = 32;
const _: () = assert!(core::mem::size_of::<n_program_claim>() == 32);
const _: () = assert!(core::mem::offset_of!(n_program_claim, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_program_claim, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_program_claim, id) == 8);
const _: () = assert!(core::mem::offset_of!(n_program_claim, current) == 12);
const _: () = assert!(core::mem::offset_of!(n_program_claim, type_) == 16);
/// パッケージが宣言するコマンド。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_program_command {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub name: *const u8,
    pub name_bytes: u64,
    /// 起動するビューの中の完全なパス。
    pub path: *const u8,
    pub path_bytes: u64,
    /// 宣言がパスの後ろに渡す引数を、それぞれ 0 の byte で終えて並べたもの。
    pub arguments: *const u8,
    pub arguments_count: u64,
    pub argument_count: u32,
    pub reserved_tail: u32,
}
impl Default for n_program_command {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_PROGRAM_COMMAND_FIRST_BYTES: u32 = 64;
const _: () = assert!(core::mem::size_of::<n_program_command>() == 64);
const _: () = assert!(core::mem::offset_of!(n_program_command, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_program_command, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_program_command, name) == 8);
const _: () = assert!(core::mem::offset_of!(n_program_command, path) == 24);
const _: () = assert!(core::mem::offset_of!(n_program_command, arguments) == 40);
const _: () = assert!(core::mem::offset_of!(n_program_command, argument_count) == 56);
const _: () = assert!(core::mem::offset_of!(n_program_command, reserved_tail) == 60);
/// 文書を選ぶ窓の種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_document_ask_kind(pub u32);
impl n_document_ask_kind {
    /// ある文書を一つ選ぶ。
    pub const OPEN: n_document_ask_kind = n_document_ask_kind(1);
    /// ある文書か新しい名前を一つ選ぶ。上書きは窓が確かめる。
    pub const SAVE: n_document_ask_kind = n_document_ask_kind(2);
    /// ある文書を一つ以上選ぶ。
    pub const OPEN_MANY: n_document_ask_kind = n_document_ask_kind(3);
    /// あるフォルダーを一つ選ぶ。
    pub const FOLDER: n_document_ask_kind = n_document_ask_kind(4);
}
pub const N_DOCUMENT_ASK_KIND_OPEN: n_document_ask_kind = n_document_ask_kind::OPEN;
pub const N_DOCUMENT_ASK_KIND_SAVE: n_document_ask_kind = n_document_ask_kind::SAVE;
pub const N_DOCUMENT_ASK_KIND_OPEN_MANY: n_document_ask_kind = n_document_ask_kind::OPEN_MANY;
pub const N_DOCUMENT_ASK_KIND_FOLDER: n_document_ask_kind = n_document_ask_kind::FOLDER;
/// プログラムの一覧のスナップショット。
#[repr(C)]
pub struct n_program_list {
    _opaque: [u8; 0],
}
/// 文書の種類の組のスナップショット。
#[repr(C)]
pub struct n_program_claim_list {
    _opaque: [u8; 0],
}
/// コマンドのスナップショット。
#[repr(C)]
pub struct n_program_command_list {
    _opaque: [u8; 0],
}
/// 文書を選ぶ窓で利用者が選んだ完全なパス。
#[repr(C)]
pub struct n_document_choice {
    _opaque: [u8; 0],
}
unsafe extern "C" {
    /// 台帳の全部のプログラム（表示名は今の言語）。
    pub fn n_programs_list(result: *mut *mut n_program_list) -> n_result;
    /// プログラムの番号（身元の program）の一つの記録（一覧の項 0）。台帳は宣言の文書から同じ番号を作って引き、language の
    /// 表示名を返す。マシンと呼ぶ側の利用者の世代のどのプログラムでもなければ not_found：登録されていないプログラムか、その
    /// パッケージが消された。
    pub fn n_program_by_number(number: u64, language: n_language, result: *mut *mut n_program_list) -> n_result;
    pub fn n_program_list_count(list: *mut n_program_list) -> usize;
    /// 項 index。範囲の外は not_found。
    pub fn n_program_list_item(list: *mut n_program_list, index: usize, program: *mut n_program) -> n_result;
    pub fn n_program_list_release(list: *mut n_program_list);
    /// 一覧の項 index のプログラムをデスクトップのアプリとして起こし、アプリの番号を返す。宣言の引数の後ろに、document が空で
    /// なければ最後の引数として渡す。capabilities は子に渡す能力（実行できる記憶を新しく作る権利を、シェルとファイルが起こす
    /// アプリに渡すなど）。
    pub fn n_program_run(list: *mut n_program_list, index: usize, document: *const u8, document_bytes: usize, capabilities: *const n_capability, capabilities_count: usize, result: *mut u64) -> n_result;
    /// 文書を、呼ぶ側の利用者がその種類を開くプログラムで開き、アプリの番号を返す。開くプログラムが無ければ not_found。
    pub fn n_program_open_document(path: *const u8, path_bytes: usize, capabilities: *const n_capability, capabilities_count: usize, result: *mut u64) -> n_result;
    /// 全部の文書の種類の組。
    pub fn n_program_claims(result: *mut *mut n_program_claim_list) -> n_result;
    pub fn n_program_claim_list_count(list: *mut n_program_claim_list) -> usize;
    pub fn n_program_claim_list_item(list: *mut n_program_claim_list, index: usize, claim: *mut n_program_claim) -> n_result;
    pub fn n_program_claim_list_release(list: *mut n_program_claim_list);
    /// マシンの世代と呼ぶ側の利用者の世代のパッケージが宣言するコマンド。name が空なら全部、ほかはその名前のもの（ASCII の
    /// 大文字と小文字を区別しない。無ければ not_found）。同じ名前が両方の世代にあれば、マシンのものだけ。
    pub fn n_program_commands(name: *const u8, name_bytes: usize, result: *mut *mut n_program_command_list) -> n_result;
    pub fn n_program_command_list_count(list: *mut n_program_command_list) -> usize;
    pub fn n_program_command_list_item(list: *mut n_program_command_list, index: usize, command: *mut n_program_command) -> n_result;
    pub fn n_program_command_list_release(list: *mut n_program_command_list);
    /// 呼ぶ側の利用者の、台帳の番号 id の起動の入口を出す場所を決める（menu と desktop の和。ほかの旗は invalid）。
    pub fn n_program_place(id: u32, flags: n_program_flags) -> n_result;
    /// 呼ぶ側の利用者の、文書の種類 type の既定を台帳の番号 id のプログラムにする。
    pub fn n_program_choose(id: u32, type_: *const u8, type_bytes: usize) -> n_result;
    /// システムの窓で利用者に文書かフォルダーを選ばせる。start は窓の初めの場所（文書の完全なパス、新しい名前、空なら利用者の
    /// Documents）。呼んだスレッドは窓が閉じるまで待つ。利用者がやめたら cancelled。
    pub fn n_document_ask(kind: n_document_ask_kind, start: *const u8, start_bytes: usize, result: *mut *mut n_document_choice) -> n_result;
    /// 選ばれたパスの数（open_many のほかは 1）。
    pub fn n_document_choice_count(choice: *mut n_document_choice) -> usize;
    /// index 番目の完全なパスを path に容量まで書き、全部の byte の数を返す。範囲の外は not_found。
    pub fn n_document_choice_item(choice: *mut n_document_choice, index: usize, path: *mut u8, path_capacity: usize) -> n_result;
    pub fn n_document_choice_release(choice: *mut n_document_choice);
}

// ---- session ----

/// セッションの知らせの種類。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_service_session_kind(pub u32);
impl n_service_session_kind {
    /// セッションが始まった。
    pub const BEGIN: n_service_session_kind = n_service_session_kind(2);
    /// セッションが終わった。
    pub const END: n_service_session_kind = n_service_session_kind(3);
}
pub const N_SERVICE_SESSION_KIND_BEGIN: n_service_session_kind = n_service_session_kind::BEGIN;
pub const N_SERVICE_SESSION_KIND_END: n_service_session_kind = n_service_session_kind::END;
/// サービスの実例の状態。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_service_state(pub u32);
impl n_service_state {
    /// 動いていない。要求が来れば起こす。
    pub const STOPPED: n_service_state = n_service_state(0);
    /// 依存の準備を待っている。
    pub const WAITING: n_service_state = n_service_state(1);
    /// 起こした。準備の知らせを待っている。
    pub const STARTING: n_service_state = n_service_state(2);
    /// 準備の知らせを受けた。
    pub const RUNNING: n_service_state = n_service_state(3);
    /// 落ちた。宣言の間隔の後に起こし直す。
    pub const BACKOFF: n_service_state = n_service_state(4);
    /// 起こし直しを諦めた。restart の依頼を待つ。
    pub const FAILED: n_service_state = n_service_state(5);
    /// プログラムがこの媒体に無い（宣言で許されている）。
    pub const ABSENT: n_service_state = n_service_state(6);
}
pub const N_SERVICE_STATE_STOPPED: n_service_state = n_service_state::STOPPED;
pub const N_SERVICE_STATE_WAITING: n_service_state = n_service_state::WAITING;
pub const N_SERVICE_STATE_STARTING: n_service_state = n_service_state::STARTING;
pub const N_SERVICE_STATE_RUNNING: n_service_state = n_service_state::RUNNING;
pub const N_SERVICE_STATE_BACKOFF: n_service_state = n_service_state::BACKOFF;
pub const N_SERVICE_STATE_FAILED: n_service_state = n_service_state::FAILED;
pub const N_SERVICE_STATE_ABSENT: n_service_state = n_service_state::ABSENT;
/// 管理者への操作（管理者の級以上）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_service_control(pub u32);
impl n_service_control {
    pub const RESTART: n_service_control = n_service_control(3);
    pub const STOP: n_service_control = n_service_control(4);
}
pub const N_SERVICE_CONTROL_RESTART: n_service_control = n_service_control::RESTART;
pub const N_SERVICE_CONTROL_STOP: n_service_control = n_service_control::STOP;
/// サービスの実例の今。装置の実装の実例は name と program が実装のイメージの名、argument が装置の id の 16 進数。
/// OS の印の無いパッケージのサービスはセッションごとの実例で、argument はセッションの番号の 10 進数。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_service_status {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub name: [u8; 64],
    pub argument: [u8; 16],
    pub program: [u8; 64],
    /// 起こす級（0 は利用者、1 は管理者、2 はシステム）。
    pub identity_class: u32,
    pub state: n_service_state,
    /// 今の健康な期間に起こし直した回数。
    pub restarts: u32,
    pub restarts_allowed: u32,
    /// 動いているアプリの番号。無ければ 0。
    pub app: u64,
    /// 最後に起こせなかったか諦めたわけ（負の結果コード）。起こせたら 0。
    pub failure: i64,
    /// その状態に入った単調時計の ns。
    pub state_since: u64,
}
impl Default for n_service_status {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_SERVICE_STATUS_FIRST_BYTES: u32 = 192;
const _: () = assert!(core::mem::size_of::<n_service_status>() == 192);
const _: () = assert!(core::mem::offset_of!(n_service_status, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_service_status, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_service_status, name) == 8);
const _: () = assert!(core::mem::offset_of!(n_service_status, argument) == 72);
const _: () = assert!(core::mem::offset_of!(n_service_status, program) == 88);
const _: () = assert!(core::mem::offset_of!(n_service_status, identity_class) == 152);
const _: () = assert!(core::mem::offset_of!(n_service_status, state) == 156);
const _: () = assert!(core::mem::offset_of!(n_service_status, restarts) == 160);
const _: () = assert!(core::mem::offset_of!(n_service_status, restarts_allowed) == 164);
const _: () = assert!(core::mem::offset_of!(n_service_status, app) == 168);
const _: () = assert!(core::mem::offset_of!(n_service_status, failure) == 176);
const _: () = assert!(core::mem::offset_of!(n_service_status, state_since) == 184);
/// 機械の電源の変更。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_machine_power_op(pub u32);
impl n_machine_power_op {
    pub const POWER_OFF: n_machine_power_op = n_machine_power_op(1);
    pub const REBOOT: n_machine_power_op = n_machine_power_op(2);
    pub const SLEEP: n_machine_power_op = n_machine_power_op(4);
    pub const HIBERNATE: n_machine_power_op = n_machine_power_op(5);
}
pub const N_MACHINE_POWER_OP_POWER_OFF: n_machine_power_op = n_machine_power_op::POWER_OFF;
pub const N_MACHINE_POWER_OP_REBOOT: n_machine_power_op = n_machine_power_op::REBOOT;
pub const N_MACHINE_POWER_OP_SLEEP: n_machine_power_op = n_machine_power_op::SLEEP;
pub const N_MACHINE_POWER_OP_HIBERNATE: n_machine_power_op = n_machine_power_op::HIBERNATE;
/// 画面の絵の大きさ（画素）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_screen_size {
    pub width: u32,
    pub height: u32,
}
impl Default for n_screen_size {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_screen_size>() == 8);
const _: () = assert!(core::mem::offset_of!(n_screen_size, width) == 0);
const _: () = assert!(core::mem::offset_of!(n_screen_size, height) == 4);
/// サービスの実例の一覧のスナップショット。
#[repr(C)]
pub struct n_service_list {
    _opaque: [u8; 0],
}
/// 画面の部分の絵（0xAARRGGBB の画素、行の間は width 画素）。
#[repr(C)]
pub struct n_screen_picture {
    _opaque: [u8; 0],
}
unsafe extern "C" {
    /// 依存する者を起こしてよいと管理者に知らせる（管理者が起こしたサービスだけ）。
    pub fn n_service_ready() -> n_result;
    /// セッションの始めか終わりを管理者に知らせる。受けるのは宣言のケイパビリティに identity_grant を持つサービスからだけ。
    pub fn n_service_session(kind: n_service_session_kind, user: u32, session: u32) -> n_result;
    /// 全部のサービスの実例（設定の窓の「サービス」の頁）。
    pub fn n_services_list(result: *mut *mut n_service_list) -> n_result;
    pub fn n_service_list_count(list: *mut n_service_list) -> usize;
    pub fn n_service_list_item(list: *mut n_service_list, index: usize, status: *mut n_service_status) -> n_result;
    /// 項 index の実例で最後に終わったアプリの終わり方。まだ終わっていなければ kind が 0。
    pub fn n_service_list_end(list: *mut n_service_list, index: usize, end: *mut n_app_end) -> n_result;
    pub fn n_service_list_release(list: *mut n_service_list);
    /// name と argument の実例を起こし直すか止める。
    pub fn n_services_control(op: n_service_control, name: *const u8, name_bytes: usize, argument: *const u8, argument_bytes: usize) -> n_result;
    /// 呼ぶ側のセッションを終え、ログインの窓へ戻る。
    pub fn n_session_end() -> n_result;
    /// 機械を止めるか起動し直す（power_off か reboot）。戻るのは失敗の時だけ。
    pub fn n_machine_power(op: n_machine_power_op) -> n_result;
    /// 利用者が選んだ電源の変更：アプリは窓を残して取りやめられ、すぐ戻る。進み方はシェルが電源の状態で読む。
    pub fn n_machine_choose(op: n_machine_power_op) -> n_result;
    /// 画面 screen（画面の一覧の id。0 は主画面）の絵。
    pub fn n_machine_screen(screen: u32, result: *mut *mut n_screen_picture) -> n_result;
    pub fn n_screen_picture_size(picture: *mut n_screen_picture, size: *mut n_screen_size);
    /// 画素を pixels に容量まで写し、全部の画素の数（width × height）を返す。
    pub fn n_screen_picture_pixels(picture: *mut n_screen_picture, pixels: *mut u32, pixels_capacity: usize) -> n_result;
    pub fn n_screen_picture_release(picture: *mut n_screen_picture);
}

// ---- setting ----

/// 見張りの宛先の「全部」（setting_watch の domain と key）。領域 program と同じ数なので、domain に渡すと全部の領域になる。
pub const N_SETTING_ANY: u32 = 4294967295;
/// 値の byte の数の上限。
pub const N_SETTING_VALUE_MAX: u32 = 65536;
/// 鍵の名の byte の数の上限（終わりの 0 を含む）。名は ASCII の小文字、数字、'.'、'-'。
pub const N_SETTING_NAME_MAX: u32 = 48;
/// 選べる値の一覧（choices）の長さの上限。
pub const N_SETTING_CHOICES_MAX: u32 = 16;
/// 領域 time の鍵：利用者の時間帯の tz の名（string、利用者ごと）。空は自動（機械の地方時）。読むのは time_zone_user。
pub const N_SETTING_TIME_ZONE: u32 = 0;
/// 領域 network の鍵：網とプログラムがこの機械を指す名前（string、RFC 1123 2.1 のホスト名のラベル）。読むのは machine_name。
pub const N_SETTING_MACHINE_NAME: u32 = 5;
/// 設定の領域。program はアプリの鍵の領域で、適用の相手が無い。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_domain(pub u32);
impl n_setting_domain {
    /// 起動より前に要る値（開発用のカーネルだけが宣言する）。
    pub const BOOT: n_setting_domain = n_setting_domain(0);
    pub const AUDIO: n_setting_domain = n_setting_domain(1);
    pub const DISPLAY: n_setting_domain = n_setting_domain(2);
    pub const WINDOW: n_setting_domain = n_setting_domain(3);
    pub const INPUT: n_setting_domain = n_setting_domain(4);
    pub const POWER: n_setting_domain = n_setting_domain(5);
    pub const NETWORK: n_setting_domain = n_setting_domain(6);
    pub const TIME: n_setting_domain = n_setting_domain(7);
    pub const LANGUAGE: n_setting_domain = n_setting_domain(8);
    pub const PACKAGES: n_setting_domain = n_setting_domain(9);
    /// 呼ぶ側のプログラムの鍵。
    pub const PROGRAM: n_setting_domain = n_setting_domain(4294967295);
}
pub const N_SETTING_DOMAIN_BOOT: n_setting_domain = n_setting_domain::BOOT;
pub const N_SETTING_DOMAIN_AUDIO: n_setting_domain = n_setting_domain::AUDIO;
pub const N_SETTING_DOMAIN_DISPLAY: n_setting_domain = n_setting_domain::DISPLAY;
pub const N_SETTING_DOMAIN_WINDOW: n_setting_domain = n_setting_domain::WINDOW;
pub const N_SETTING_DOMAIN_INPUT: n_setting_domain = n_setting_domain::INPUT;
pub const N_SETTING_DOMAIN_POWER: n_setting_domain = n_setting_domain::POWER;
pub const N_SETTING_DOMAIN_NETWORK: n_setting_domain = n_setting_domain::NETWORK;
pub const N_SETTING_DOMAIN_TIME: n_setting_domain = n_setting_domain::TIME;
pub const N_SETTING_DOMAIN_LANGUAGE: n_setting_domain = n_setting_domain::LANGUAGE;
pub const N_SETTING_DOMAIN_PACKAGES: n_setting_domain = n_setting_domain::PACKAGES;
pub const N_SETTING_DOMAIN_PROGRAM: n_setting_domain = n_setting_domain::PROGRAM;
/// 値の形。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_type(pub u32);
impl n_setting_type {
    /// i32 の 0 か 1。
    pub const BOOL: n_setting_type = n_setting_type(0);
    /// i32。範囲は宣言の min と max。
    pub const INT: n_setting_type = n_setting_type(1);
    /// 網の相手の住所とポート（net の型と同じ並び）。
    pub const ENDPOINT: n_setting_type = n_setting_type(2);
    /// setting_monitor_mode。
    pub const MONITOR_MODE: n_setting_type = n_setting_type(3);
    /// setting_monitor_place。
    pub const MONITOR_PLACE: n_setting_type = n_setting_type(4);
    /// u64 の装置の番号（setting_device）。0 は無し。
    pub const DEVICE: n_setting_type = n_setting_type(5);
    /// 入力の装置ごとの記録の並び（カーネルの鍵だけ。値は自分の長さを持つ記録）。
    pub const INPUT_DEVICE: n_setting_type = n_setting_type(6);
    /// i32 の選択肢の番号。
    pub const ENUM: n_setting_type = n_setting_type(16);
    /// UTF-8（終わりの 0 なし）。最長の byte の数は宣言の max。
    pub const STRING: n_setting_type = n_setting_type(17);
    /// 網の adapter の固定の住所（住所、router、接頭辞の bit。網のサービスの鍵だけ）。
    pub const NET_FIXED: n_setting_type = n_setting_type(18);
    /// setting_auto_int。
    pub const AUTO_INT: n_setting_type = n_setting_type(19);
}
pub const N_SETTING_TYPE_BOOL: n_setting_type = n_setting_type::BOOL;
pub const N_SETTING_TYPE_INT: n_setting_type = n_setting_type::INT;
pub const N_SETTING_TYPE_ENDPOINT: n_setting_type = n_setting_type::ENDPOINT;
pub const N_SETTING_TYPE_MONITOR_MODE: n_setting_type = n_setting_type::MONITOR_MODE;
pub const N_SETTING_TYPE_MONITOR_PLACE: n_setting_type = n_setting_type::MONITOR_PLACE;
pub const N_SETTING_TYPE_DEVICE: n_setting_type = n_setting_type::DEVICE;
pub const N_SETTING_TYPE_INPUT_DEVICE: n_setting_type = n_setting_type::INPUT_DEVICE;
pub const N_SETTING_TYPE_ENUM: n_setting_type = n_setting_type::ENUM;
pub const N_SETTING_TYPE_STRING: n_setting_type = n_setting_type::STRING;
pub const N_SETTING_TYPE_NET_FIXED: n_setting_type = n_setting_type::NET_FIXED;
pub const N_SETTING_TYPE_AUTO_INT: n_setting_type = n_setting_type::AUTO_INT;
/// 値の持ち方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_scope(pub u32);
impl n_setting_scope {
    /// 機械に一つ。変えるのは管理者の級以上。
    pub const MACHINE: n_setting_scope = n_setting_scope(0);
    /// 利用者ごと。変えるのは本人。
    pub const USER: n_setting_scope = n_setting_scope(1);
    /// 装置ごと（setting_id の device）。変えるのは管理者の級以上。
    pub const DEVICE: n_setting_scope = n_setting_scope(2);
    /// 利用者ごと、プログラムごと。読み書きするのはそのプログラムだけ。
    pub const PROGRAM: n_setting_scope = n_setting_scope(3);
    /// 利用者ごと、装置ごと。変えるのは本人。
    pub const USER_DEVICE: n_setting_scope = n_setting_scope(4);
}
pub const N_SETTING_SCOPE_MACHINE: n_setting_scope = n_setting_scope::MACHINE;
pub const N_SETTING_SCOPE_USER: n_setting_scope = n_setting_scope::USER;
pub const N_SETTING_SCOPE_DEVICE: n_setting_scope = n_setting_scope::DEVICE;
pub const N_SETTING_SCOPE_PROGRAM: n_setting_scope = n_setting_scope::PROGRAM;
pub const N_SETTING_SCOPE_USER_DEVICE: n_setting_scope = n_setting_scope::USER_DEVICE;
/// 適用の仕方。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_apply(pub u32);
impl n_setting_apply {
    /// 持ち主へ渡し、その場で効く。
    pub const NOW: n_setting_apply = n_setting_apply(0);
    /// 期限つきの試し（setting_try）を経て確定する。
    pub const TRIAL: n_setting_apply = n_setting_apply(1);
    /// 持ち主へ渡し、次の起動から効く。
    pub const RESTART: n_setting_apply = n_setting_apply(2);
    /// 適用の相手が無い。保存と見張りだけ。
    pub const NONE: n_setting_apply = n_setting_apply(3);
}
pub const N_SETTING_APPLY_NOW: n_setting_apply = n_setting_apply::NOW;
pub const N_SETTING_APPLY_TRIAL: n_setting_apply = n_setting_apply::TRIAL;
pub const N_SETTING_APPLY_RESTART: n_setting_apply = n_setting_apply::RESTART;
pub const N_SETTING_APPLY_NONE: n_setting_apply = n_setting_apply::NONE;
/// 宣言の旗。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_decl_flags(pub u32);
impl n_setting_decl_flags {
    /// 値を窓に出さない（鍵の文字など）。
    pub const SECRET: n_setting_decl_flags = n_setting_decl_flags(1 << 0);
    /// この機械では効かない（持ち主の申告）。窓は出さず、settings は変更を断る。
    pub const UNAVAILABLE: n_setting_decl_flags = n_setting_decl_flags(1 << 2);
    /// setting_list の答えだけ：呼ぶ側はこの鍵を書けない（級が足りない）。
    pub const READ_ONLY: n_setting_decl_flags = n_setting_decl_flags(1 << 3);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_setting_decl_flags = n_setting_decl_flags(13);
    pub const fn contains(self, other: n_setting_decl_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_setting_decl_flags {
    type Output = n_setting_decl_flags;
    fn bitor(self, o: n_setting_decl_flags) -> n_setting_decl_flags {
        n_setting_decl_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_setting_decl_flags {
    type Output = n_setting_decl_flags;
    fn bitand(self, o: n_setting_decl_flags) -> n_setting_decl_flags {
        n_setting_decl_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_setting_decl_flags {
    fn bitor_assign(&mut self, o: n_setting_decl_flags) {
        self.0 |= o.0;
    }
}
pub const N_SETTING_DECL_FLAGS_SECRET: n_setting_decl_flags = n_setting_decl_flags::SECRET;
pub const N_SETTING_DECL_FLAGS_UNAVAILABLE: n_setting_decl_flags = n_setting_decl_flags::UNAVAILABLE;
pub const N_SETTING_DECL_FLAGS_READ_ONLY: n_setting_decl_flags = n_setting_decl_flags::READ_ONLY;
/// string の値の形。settings が変更の値を確かめる。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_form(pub u32);
impl n_setting_form {
    /// 長さだけを確かめる。
    pub const ANY: n_setting_form = n_setting_form(0);
    /// ホスト名のラベル（RFC 1123 2.1、RFC 1035 2.3.4）。
    pub const HOST_LABEL: n_setting_form = n_setting_form(1);
    /// 時間帯の表にある tz の名（time_zone_find）か、空。
    pub const TIME_ZONE: n_setting_form = n_setting_form(2);
}
pub const N_SETTING_FORM_ANY: n_setting_form = n_setting_form::ANY;
pub const N_SETTING_FORM_HOST_LABEL: n_setting_form = n_setting_form::HOST_LABEL;
pub const N_SETTING_FORM_TIME_ZONE: n_setting_form = n_setting_form::TIME_ZONE;
/// int（と auto_int の value）の数が数えるもの。設定の窓は単位で数を書き、選ぶ部品を決める。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_unit(pub u32);
impl n_setting_unit {
    /// 段の番号：min が一番弱い段、max が一番強い段。
    pub const LEVEL: n_setting_unit = n_setting_unit(0);
    pub const MILLISECONDS: n_setting_unit = n_setting_unit(1);
    pub const MINUTES: n_setting_unit = n_setting_unit(2);
    pub const PERCENT: n_setting_unit = n_setting_unit(3);
    /// TCP と UDP のポートの番号。
    pub const PORT: n_setting_unit = n_setting_unit(4);
    /// 数えるものの個数。
    pub const ITEMS: n_setting_unit = n_setting_unit(5);
}
pub const N_SETTING_UNIT_LEVEL: n_setting_unit = n_setting_unit::LEVEL;
pub const N_SETTING_UNIT_MILLISECONDS: n_setting_unit = n_setting_unit::MILLISECONDS;
pub const N_SETTING_UNIT_MINUTES: n_setting_unit = n_setting_unit::MINUTES;
pub const N_SETTING_UNIT_PERCENT: n_setting_unit = n_setting_unit::PERCENT;
pub const N_SETTING_UNIT_PORT: n_setting_unit = n_setting_unit::PORT;
pub const N_SETTING_UNIT_ITEMS: n_setting_unit = n_setting_unit::ITEMS;
/// 変更が通らなかった理由。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_reason(pub u32);
impl n_setting_reason {
    pub const OK: n_setting_reason = n_setting_reason(0);
    /// 宣言が無い。
    pub const UNKNOWN_KEY: n_setting_reason = n_setting_reason(1);
    /// 値の長さが型に合わない。
    pub const WRONG_TYPE: n_setting_reason = n_setting_reason(2);
    /// 範囲の外、選択肢の外、長すぎる。
    pub const OUT_OF_RANGE: n_setting_reason = n_setting_reason(3);
    /// 級か本人の条件を満たさない。
    pub const NOT_ALLOWED: n_setting_reason = n_setting_reason(4);
    /// 持ち主が値を受け付けなかった。
    pub const APPLY_REFUSED: n_setting_reason = n_setting_reason(5);
    /// 持ち主がいない、または期限までに答えない。
    pub const APPLY_GONE: n_setting_reason = n_setting_reason(6);
    /// 保存に失敗し、適用を戻した。
    pub const SAVE_FAILED: n_setting_reason = n_setting_reason(7);
    /// 試しの中でない（期限で戻った後を含む）。
    pub const NO_TRIAL: n_setting_reason = n_setting_reason(8);
    /// 試しの要る鍵に setting_set が来た。
    pub const NEEDS_TRIAL: n_setting_reason = n_setting_reason(9);
    /// 同じ鍵の適用の答えを待っている。
    pub const BUSY: n_setting_reason = n_setting_reason(10);
    /// 宣言の型、範囲、既定、名前が正しくない。
    pub const BAD_DECLARATION: n_setting_reason = n_setting_reason(11);
    /// setting_set_if の条件：今の値が読んだ値と違う。
    pub const NOT_THE_SAME: n_setting_reason = n_setting_reason(12);
    /// 文字が宣言の形（setting_form）に合わない。
    pub const BAD_FORM: n_setting_reason = n_setting_reason(13);
    /// この機械では効かない鍵。
    pub const UNSUPPORTED: n_setting_reason = n_setting_reason(14);
}
pub const N_SETTING_REASON_OK: n_setting_reason = n_setting_reason::OK;
pub const N_SETTING_REASON_UNKNOWN_KEY: n_setting_reason = n_setting_reason::UNKNOWN_KEY;
pub const N_SETTING_REASON_WRONG_TYPE: n_setting_reason = n_setting_reason::WRONG_TYPE;
pub const N_SETTING_REASON_OUT_OF_RANGE: n_setting_reason = n_setting_reason::OUT_OF_RANGE;
pub const N_SETTING_REASON_NOT_ALLOWED: n_setting_reason = n_setting_reason::NOT_ALLOWED;
pub const N_SETTING_REASON_APPLY_REFUSED: n_setting_reason = n_setting_reason::APPLY_REFUSED;
pub const N_SETTING_REASON_APPLY_GONE: n_setting_reason = n_setting_reason::APPLY_GONE;
pub const N_SETTING_REASON_SAVE_FAILED: n_setting_reason = n_setting_reason::SAVE_FAILED;
pub const N_SETTING_REASON_NO_TRIAL: n_setting_reason = n_setting_reason::NO_TRIAL;
pub const N_SETTING_REASON_NEEDS_TRIAL: n_setting_reason = n_setting_reason::NEEDS_TRIAL;
pub const N_SETTING_REASON_BUSY: n_setting_reason = n_setting_reason::BUSY;
pub const N_SETTING_REASON_BAD_DECLARATION: n_setting_reason = n_setting_reason::BAD_DECLARATION;
pub const N_SETTING_REASON_NOT_THE_SAME: n_setting_reason = n_setting_reason::NOT_THE_SAME;
pub const N_SETTING_REASON_BAD_FORM: n_setting_reason = n_setting_reason::BAD_FORM;
pub const N_SETTING_REASON_UNSUPPORTED: n_setting_reason = n_setting_reason::UNSUPPORTED;
/// 見張りに届いた変化。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_change(pub u32);
impl n_setting_change {
    /// 新しい値が効いた（保存済み）。
    pub const CHANGED: n_setting_change = n_setting_change(0);
    /// 試しか引く途中の値が効いた（未保存）。
    pub const ON_TRIAL: n_setting_change = n_setting_change(1);
    /// 試しが終わり前の値へ戻った。
    pub const REVERTED: n_setting_change = n_setting_change(2);
    /// 宣言（範囲、選べる値、この機械で効くか）が変わった。id の device、program、user は 0。
    pub const REDECLARED: n_setting_change = n_setting_change(3);
}
pub const N_SETTING_CHANGE_CHANGED: n_setting_change = n_setting_change::CHANGED;
pub const N_SETTING_CHANGE_ON_TRIAL: n_setting_change = n_setting_change::ON_TRIAL;
pub const N_SETTING_CHANGE_REVERTED: n_setting_change = n_setting_change::REVERTED;
pub const N_SETTING_CHANGE_REDECLARED: n_setting_change = n_setting_change::REDECLARED;
/// カーネルの鍵の宣言の旗（setting_describe）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_setting_desc_flags(pub u32);
impl n_setting_desc_flags {
    /// setting_effective は一つの値の大きさの倍数の一覧を返す。
    pub const LIST: n_setting_desc_flags = n_setting_desc_flags(1 << 0);
    /// 適用は次の起動から効く。
    pub const AT_START: n_setting_desc_flags = n_setting_desc_flags(1 << 1);
    /// 一つの値の大きさが無い：値は自分の長さを持つ記録。
    pub const RECORDS: n_setting_desc_flags = n_setting_desc_flags(1 << 2);
    /// この機械では効かない。
    pub const UNAVAILABLE: n_setting_desc_flags = n_setting_desc_flags(1 << 3);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_setting_desc_flags = n_setting_desc_flags(15);
    pub const fn contains(self, other: n_setting_desc_flags) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_setting_desc_flags {
    type Output = n_setting_desc_flags;
    fn bitor(self, o: n_setting_desc_flags) -> n_setting_desc_flags {
        n_setting_desc_flags(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_setting_desc_flags {
    type Output = n_setting_desc_flags;
    fn bitand(self, o: n_setting_desc_flags) -> n_setting_desc_flags {
        n_setting_desc_flags(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_setting_desc_flags {
    fn bitor_assign(&mut self, o: n_setting_desc_flags) {
        self.0 |= o.0;
    }
}
pub const N_SETTING_DESC_FLAGS_LIST: n_setting_desc_flags = n_setting_desc_flags::LIST;
pub const N_SETTING_DESC_FLAGS_AT_START: n_setting_desc_flags = n_setting_desc_flags::AT_START;
pub const N_SETTING_DESC_FLAGS_RECORDS: n_setting_desc_flags = n_setting_desc_flags::RECORDS;
pub const N_SETTING_DESC_FLAGS_UNAVAILABLE: n_setting_desc_flags = n_setting_desc_flags::UNAVAILABLE;
/// 値の宛先。program と user が 0 なら呼ぶ側のもの。program は呼ぶ側の身元の外を指せない。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_id {
    pub domain: n_setting_domain,
    pub key: u32,
    /// device と user_device の scope の装置（setting_device）。ほかは 0。
    pub device: u64,
    pub program: u64,
    pub user: u32,
    pub reserved: u32,
}
impl Default for n_setting_id {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_setting_id>() == 32);
const _: () = assert!(core::mem::offset_of!(n_setting_id, domain) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_id, key) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_id, device) == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_id, program) == 16);
const _: () = assert!(core::mem::offset_of!(n_setting_id, user) == 24);
const _: () = assert!(core::mem::offset_of!(n_setting_id, reserved) == 28);
/// 持ち主が決めるか、選んだ数か（auto_int の値）。automatic が 1 なら持ち主が機械の事実から決め（value は 0）、0 なら value。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_auto_int {
    pub value: i32,
    pub automatic: u32,
}
impl Default for n_setting_auto_int {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_setting_auto_int>() == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_auto_int, value) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_auto_int, automatic) == 4);
/// モニターごとの選択（monitor_mode の値。装置はモニターの番号）。全部 0 は選択なし。width 0 はモードの選択なし、bpc 0 は
/// 出せる一番深いもの。transfer は伝達の関数（sRGB が SDR、PQ と HLG が HDR）。vrr_off が 1 ならモニターが VRR を言っても
/// 使わない。sdr_white は HDR の時の SDR の白の cd/m² で、0 は BT.2100 の HDR Reference White。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_monitor_mode {
    pub width: u32,
    pub height: u32,
    pub refresh_mhz: u32,
    pub bpc: u32,
    pub transfer: u32,
    pub vrr_off: u32,
    pub sdr_white: u32,
    pub reserved: u32,
}
impl Default for n_setting_monitor_mode {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_setting_monitor_mode>() == 32);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, width) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, height) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, refresh_mhz) == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, bpc) == 12);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, transfer) == 16);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, vrr_off) == 20);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, sdr_white) == 24);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_mode, reserved) == 28);
/// モニターごとの配置（monitor_place の値）。placed 0 は自動（ほかの画面の右）。x、y はほかの画面と同じ座標で、負でもよい。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_monitor_place {
    pub x: i32,
    pub y: i32,
    pub placed: u32,
}
impl Default for n_setting_monitor_place {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_setting_monitor_place>() == 12);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_place, x) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_place, y) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_monitor_place, placed) == 8);
/// 網の adapter の固定の住所（net_fixed の値。装置は adapter の MAC の setting_device）。ip の family が any なら固定せず、
/// IPv4 は DHCP、IPv6 はルーターの案内と DHCPv6 に従う。gateway の family が any なら router なし。prefix は接頭辞の bit の数。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_net_fixed {
    pub ip: n_net_ip,
    pub gateway: n_net_ip,
    pub prefix: u8,
    pub reserved: [u8; 7],
}
impl Default for n_setting_net_fixed {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_setting_net_fixed>() == 56);
const _: () = assert!(core::mem::offset_of!(n_setting_net_fixed, ip) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_net_fixed, gateway) == 24);
const _: () = assert!(core::mem::offset_of!(n_setting_net_fixed, prefix) == 48);
const _: () = assert!(core::mem::offset_of!(n_setting_net_fixed, reserved) == 49);
/// 鍵の宣言。アプリの鍵（領域 program）は人に見せる文（label、about、options）を持ち、システムの鍵は空にする（設定の窓が
/// 鍵の名で文を引く）。保存された値は鍵の名で結ばれるので、版の間で番号を変えても値は残り、名を変えると前の値は届かない。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_decl {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub domain: n_setting_domain,
    pub key: u32,
    pub type_: n_setting_type,
    pub scope: n_setting_scope,
    pub apply: n_setting_apply,
    pub flags: n_setting_decl_flags,
    /// string の値の形。ほかの型は any。
    pub form: n_setting_form,
    /// int と auto_int の値の意味。
    pub unit: n_setting_unit,
    /// int・auto_int：範囲。string：max が最長の byte の数。enum：max が選択肢の数 − 1。bool：0 と 1。
    pub min: i64,
    pub max: i64,
    /// bool・int・enum の既定。
    pub fallback: i64,
    /// 選べる値：choice_count が 0 なら min から step ごと（step の 0 は 1 と同じ）、ほかは choices の前の choice_count 個
    /// （昇順、範囲の中）。enum の choices は今選べる選択肢の番号で、0 個なら全部。
    pub step: i32,
    pub choice_count: u32,
    pub choices: [i32; 16],
    /// string の既定。
    pub fallback_text: [u8; 128],
    pub name: [u8; 48],
    pub label: [u8; 64],
    pub about: [u8; 160],
    /// enum の選択肢の名を max + 1 個、0 の byte で区切って並べる。
    pub options: [u8; 256],
}
impl Default for n_setting_decl {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_SETTING_DECL_FIRST_BYTES: u32 = 792;
const _: () = assert!(core::mem::size_of::<n_setting_decl>() == 792);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, domain) == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, key) == 12);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, type_) == 16);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, scope) == 20);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, apply) == 24);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, flags) == 28);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, form) == 32);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, unit) == 36);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, min) == 40);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, max) == 48);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, fallback) == 56);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, step) == 64);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, choice_count) == 68);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, choices) == 72);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, fallback_text) == 136);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, name) == 264);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, label) == 312);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, about) == 376);
const _: () = assert!(core::mem::offset_of!(n_setting_decl, options) == 536);
/// カーネルに持ち主のある鍵の宣言（setting_describe）。人に見せる文はカーネルに無く、設定の窓が name で引く。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_desc {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub domain: n_setting_domain,
    pub key: u32,
    pub type_: n_setting_type,
    /// 一つの値の byte の数。records は 0。
    pub size: u32,
    /// 今の事実。
    pub flags: n_setting_desc_flags,
    pub scope: n_setting_scope,
    /// bool、int、enum の範囲。enum は 0 から選択肢の数 − 1。
    pub low: i64,
    pub high: i64,
    /// bool、int、enum の既定：持ち主が最初の適用の前に従っていた値。at_start の鍵では今回の起動が読んだ値。
    pub fallback: i64,
    /// サービス settings の宣言の名（setting_decl の name）。
    pub name: [u8; 48],
    pub unit: n_setting_unit,
    pub step: i32,
    pub choice_count: u32,
    pub choices: [i32; 16],
    pub reserved_tail: u32,
}
impl Default for n_setting_desc {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_SETTING_DESC_FIRST_BYTES: u32 = 184;
const _: () = assert!(core::mem::size_of::<n_setting_desc>() == 184);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, domain) == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, key) == 12);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, type_) == 16);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, size) == 20);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, flags) == 24);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, scope) == 28);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, low) == 32);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, high) == 40);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, fallback) == 48);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, name) == 56);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, unit) == 104);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, step) == 108);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, choice_count) == 112);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, choices) == 116);
const _: () = assert!(core::mem::offset_of!(n_setting_desc, reserved_tail) == 180);
/// 見張りに届いた一通。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_changed {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub id: n_setting_id,
    pub what: n_setting_change,
    /// on_trial：試しの期限までのミリ秒（引く途中は 0）。
    pub remaining_ms: u32,
}
impl Default for n_setting_changed {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_SETTING_CHANGED_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_setting_changed>() == 48);
const _: () = assert!(core::mem::offset_of!(n_setting_changed, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_changed, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_changed, id) == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_changed, what) == 40);
const _: () = assert!(core::mem::offset_of!(n_setting_changed, remaining_ms) == 44);
/// 持ち主への適用の依頼（setting_owner_take）。答えは serial で setting_owner_answer へ。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_setting_owner_request {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub id: n_setting_id,
    pub serial: u32,
    pub reserved_tail: u32,
}
impl Default for n_setting_owner_request {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_SETTING_OWNER_REQUEST_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_setting_owner_request>() == 48);
const _: () = assert!(core::mem::offset_of!(n_setting_owner_request, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_setting_owner_request, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_setting_owner_request, id) == 8);
const _: () = assert!(core::mem::offset_of!(n_setting_owner_request, serial) == 40);
const _: () = assert!(core::mem::offset_of!(n_setting_owner_request, reserved_tail) == 44);
/// 設定の見張り：見張る値が変わるたびに、チャネル（setting_watch_channel）に setting_changed が一通ずつ届く。
#[repr(C)]
pub struct n_setting_watch {
    _opaque: [u8; 0],
}
unsafe extern "C" {
    /// 装置を指す番号（同じ文字は同じ番号。モニターの識別子など）。0 にはならない。
    pub fn n_setting_device(text: *const u8, text_bytes: usize, result: *mut u64) -> n_result;
    /// 値を value に容量まで書き、値の全部の byte の数を返す。保存された値が無ければ今の値か既定。
    pub fn n_setting_get(id: *const n_setting_id, value: *mut u8, value_capacity: usize) -> n_result;
    /// i32 の値（bool、int、enum）。値の長さが 4 でなければ protocol。
    pub fn n_setting_get_int(id: *const n_setting_id, result: *mut i32) -> n_result;
    /// 値を確かめ、適用し、保存し、見張りへ知らせる。失敗すれば前の値へ戻し、reason に理由を書く（成功は ok）。
    pub fn n_setting_set(id: *const n_setting_id, value: *const u8, value_count: usize, reason: *mut n_setting_reason) -> n_result;
    pub fn n_setting_set_int(id: *const n_setting_id, value: i32, reason: *mut n_setting_reason) -> n_result;
    /// 今の値が expected のときだけ書く（読んで直す者がほかの変更を消さない）。違えば busy で、reason は not_the_same。
    pub fn n_setting_set_if(id: *const n_setting_id, expected: *const u8, expected_count: usize, value: *const u8, value_count: usize, reason: *mut n_setting_reason) -> n_result;
    /// 期限つきの試し：trial_ms の間に setting_commit が来なければ settings が前の値へ戻す。revert_to は保存された値が無い時に
    /// 戻す先（空なら無い）。
    pub fn n_setting_try(id: *const n_setting_id, value: *const u8, value_count: usize, revert_to: *const u8, revert_to_count: usize, trial_ms: u32, reason: *mut n_setting_reason) -> n_result;
    /// 見せるだけの適用（引いている途中の滑り棒など）。保存しない。setting_commit で今の値を保存し、setting_revert かこの
    /// プロセスの接続が閉じると前の値へ戻る。続けて呼んでよく、戻す先は最初の前の値。試しの要る鍵は断る（needs_trial）。
    pub fn n_setting_preview(id: *const n_setting_id, value: *const u8, value_count: usize, reason: *mut n_setting_reason) -> n_result;
    /// 試しか見せるだけの値を保存して確定する。
    pub fn n_setting_commit(id: *const n_setting_id, reason: *mut n_setting_reason) -> n_result;
    /// 試しか見せるだけの値をやめ、前の値へ戻す。
    pub fn n_setting_revert(id: *const n_setting_id, reason: *mut n_setting_reason) -> n_result;
    /// 見張りを開く。domain か key に setting_any。
    pub fn n_setting_watch_open(domain: u32, key: u32, result: *mut *mut n_setting_watch) -> n_result;
    /// 見張りの知らせが届くチャネル（receivable で待つ）。見張りが持ち、閉じない。
    pub fn n_setting_watch_channel(watch: *mut n_setting_watch) -> n_channel;
    /// この見張りへの知らせの数。settings は知らせを送る前に増やすので、待たずに変わったかを知りたい読み手は、前に見た数と
    /// 比べる（カーネルに入らない）。
    pub fn n_setting_watch_changes(watch: *mut n_setting_watch) -> u64;
    /// 届いた一通を取る。無ければ not_ready。
    pub fn n_setting_watch_take(watch: *mut n_setting_watch, change: *mut n_setting_changed) -> n_result;
    /// 見張りを閉じる。
    pub fn n_setting_watch_close(watch: *mut n_setting_watch);
    /// 見える宣言を declarations に容量まで書き、全部の数を返す。
    pub fn n_setting_list(declarations: *mut n_setting_decl, declarations_capacity: usize, declarations_element_bytes: usize) -> n_result;
    /// プログラムの鍵の宣言（プログラムの始めに一度。同じ宣言を繰り返してよい）。型か範囲を変えると、合わない値は捨てられる。
    pub fn n_setting_declare(declarations: *const n_setting_decl, declarations_count: usize, declarations_element_bytes: usize, reason: *mut n_setting_reason) -> n_result;
    /// 領域の持ち主（システムのサービス）になる：専用の接続を開いて領域の鍵の宣言を送り、settings が宣言の全部を受け入れるまで
    /// until まで待って、そのチャネルを返す。戻った後は、ほかのプログラムがその鍵を読み書きできる（依存する者を起動してよいと
    /// 知らせる service_ready はこの後に呼ぶ）。宣言は順に入り、断られた宣言があればその結果コードで失敗して接続を閉じる。
    /// 接続を閉じれば持ち主でなくなる。適用の依頼は setting_owner_take で取る。
    pub fn n_setting_owner_open(declarations: *const n_setting_decl, declarations_count: usize, declarations_element_bytes: usize, until: u64, result: *mut n_channel) -> n_result;
    /// 機械の事実が変わって鍵の範囲や選べる値やこの機械で効くかが変わった時、同じ接続から宣言し直す。答えは待たず、
    /// setting_owner_take が受ける。
    pub fn n_setting_owner_declare(owner: n_channel, declarations: *const n_setting_decl, declarations_count: usize, declarations_element_bytes: usize) -> n_result;
    /// 適用の依頼を一つ取る：request と、値を value に書き、値の byte の数を返す。値が容量より長ければ取らずに長さだけを返す。
    /// 断られた宣言の答えが先に届いていれば、その結果コードで失敗する。依頼が無ければ not_ready。
    pub fn n_setting_owner_take(owner: n_channel, request: *mut n_setting_owner_request, value: *mut u8, value_capacity: usize) -> n_result;
    /// 依頼 serial への答え：result は 0 か負の結果コード。
    pub fn n_setting_owner_answer(owner: n_channel, serial: u32, result: i64) -> n_result;
    /// 前面の利用者が変わった（セッションのサービスだけが呼べる）。
    pub fn n_setting_session(user: u32) -> n_result;
    /// 機械の名前（RFC 1123 2.1 のホスト名のラベル、63 byte まで）を name に容量まで書き、全部の byte の数を返す。最初の起動で
    /// 網のサービスが名を付ける前は not_ready。変わったことは setting_watch(setting_domain network、setting_machine_name) で聞く。
    pub fn n_machine_name(name: *mut u8, name_capacity: usize) -> n_result;
    /// カーネルが今効かせている値を value に容量まで書き、全部の byte の数を返す。
    pub fn n_setting_effective(domain: n_setting_domain, key: u32, value: *mut u8, value_capacity: usize) -> n_result;
    /// カーネルに持ち主のある鍵のうち、(domain, key) かその後で一番前のものの宣言。(boot, 0) から始めて答えの key + 1 を次に
    /// 問えば全部を読める。もう無ければ not_found。
    pub fn n_setting_describe(domain: n_setting_domain, key: u32, desc: *mut n_setting_desc) -> n_result;
    /// 領域 domain のカーネルの値（setting_effective）が変わると受け取れる見張り。
    pub fn n_setting_effective_watch(domain: n_setting_domain, result: *mut n_watch) -> n_result;
}

// ---- sound ----

/// 効果音と WAV の読み手の率（Hz）。
pub const N_SOUND_RATE: u32 = 48000;
/// 流れが混ぜる前に持てる frame の数（sound_rate で約 170 ms）。
pub const N_SOUND_QUEUE: u32 = 8192;
/// 左右一組の標本（audio_sample の s16 の 2 channel の frame）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_sound_frame {
    pub left: i16,
    pub right: i16,
}
impl Default for n_sound_frame {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_sound_frame>() == 4);
const _: () = assert!(core::mem::offset_of!(n_sound_frame, left) == 0);
const _: () = assert!(core::mem::offset_of!(n_sound_frame, right) == 2);
/// 効果音の波の形。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_sound_wave(pub u32);
impl n_sound_wave {
    pub const SINE: n_sound_wave = n_sound_wave(0);
    pub const SQUARE: n_sound_wave = n_sound_wave(1);
    pub const TRIANGLE: n_sound_wave = n_sound_wave(2);
    pub const SAW: n_sound_wave = n_sound_wave(3);
    /// 周期ごとに新しい高さを取る雑音。音の高さが雑音の色になる。
    pub const NOISE: n_sound_wave = n_sound_wave(4);
}
pub const N_SOUND_WAVE_SINE: n_sound_wave = n_sound_wave::SINE;
pub const N_SOUND_WAVE_SQUARE: n_sound_wave = n_sound_wave::SQUARE;
pub const N_SOUND_WAVE_TRIANGLE: n_sound_wave = n_sound_wave::TRIANGLE;
pub const N_SOUND_WAVE_SAW: n_sound_wave = n_sound_wave::SAW;
pub const N_SOUND_WAVE_NOISE: n_sound_wave = n_sound_wave::NOISE;
/// WAV の文書の読み手。整数の PCM（8、16、24、32 bit）と 32 bit の浮動小数点の、どの channel の数（1 なら左右に同じ音、
/// 3 以上なら初めの二つ）とどの率（sound_rate へ変える）も読む。
#[repr(C)]
pub struct n_wav {
    _opaque: [u8; 0],
}
/// WAV の文書の形式。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_wav_format {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    /// 文書の率（Hz）。
    pub rate: u32,
    /// 文書の frame の数。
    pub frames: u32,
    pub channels: u32,
    /// 標本の bit の数。
    pub bits: u32,
}
impl Default for n_wav_format {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_WAV_FORMAT_FIRST_BYTES: u32 = 24;
const _: () = assert!(core::mem::size_of::<n_wav_format>() == 24);
const _: () = assert!(core::mem::offset_of!(n_wav_format, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_wav_format, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_wav_format, rate) == 8);
const _: () = assert!(core::mem::offset_of!(n_wav_format, frames) == 12);
const _: () = assert!(core::mem::offset_of!(n_wav_format, channels) == 16);
const _: () = assert!(core::mem::offset_of!(n_wav_format, bits) == 20);
unsafe extern "C" {
    /// プログラムを待たせない効果音：ms ミリ秒の間に hz から hz2 へ滑る音を鳴らす（hz2 が 0 なら hz のまま）。効果音は順に
    /// 鳴り、流れに収まらない時は鳴らさずに busy を返す。sound_queue より長い音は too_large。音の流れを開けなければ、その
    /// 結果コード。hz か ms が 0 なら invalid。
    pub fn n_sound_effect(hz: u32, hz2: u32, ms: u32, wave: n_sound_wave) -> n_result;
    /// path（今のフォルダーからの道か完全な道）の WAV の文書を開く。開けなければ文書を開く結果コード、WAV でないか読めない
    /// 形の WAV なら unsupported、音の塊が無いか途中で切れていれば corrupt。
    pub fn n_wav_open(path: *const u8, path_bytes: usize, result: *mut *mut n_wav) -> n_result;
    /// 読み手を閉じる。
    pub fn n_wav_close(wav: *mut n_wav);
    /// 文書の形式を format に書く。
    pub fn n_wav_info(wav: *mut n_wav, format: *mut n_wav_format) -> n_result;
    /// 次に読む所を文書の frame の番号 frame にする（終わりより後なら終わり）。
    pub fn n_wav_seek(wav: *mut n_wav, frame: u32);
    /// sound_rate の frame を frames に読み、読んだ数を返す。終わりに着けば容量より少ない。
    pub fn n_wav_read(wav: *mut n_wav, frames: *mut n_sound_frame, frames_capacity: usize) -> n_result;
    /// 文書の frame の番号 frame の時刻（ms）。
    pub fn n_wav_ms(wav: *mut n_wav, frame: u32) -> u32;
}

// ---- terminal ----

/// コンソール（窓の管理が無い機械のキー）。メッセージはキーの押下の記録で、console_receive が字にする。
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct n_console {
    pub handle: i32,
}
pub const N_CONSOLE_RECEIVABLE: u32 = 1;
pub const N_CONSOLE_CLOSED: u32 = 4;
/// 端末の升の格子。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_terminal_grid {
    pub columns: u32,
    pub rows: u32,
}
impl Default for n_terminal_grid {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_terminal_grid>() == 8);
const _: () = assert!(core::mem::offset_of!(n_terminal_grid, columns) == 0);
const _: () = assert!(core::mem::offset_of!(n_terminal_grid, rows) == 4);
/// キーの修飾（窓の事象と同じ bit）。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_key_modifier(pub u32);
impl n_key_modifier {
    pub const SHIFT: n_key_modifier = n_key_modifier(1 << 0);
    pub const CTRL: n_key_modifier = n_key_modifier(1 << 1);
    pub const ALT: n_key_modifier = n_key_modifier(1 << 2);
    pub const SUPER: n_key_modifier = n_key_modifier(1 << 3);
    /// Caps Lock が入っている。
    pub const CAPS: n_key_modifier = n_key_modifier(1 << 4);
    pub const RIGHT_ALT: n_key_modifier = n_key_modifier(1 << 5);
    /// Num Lock が入っている。
    pub const NUM: n_key_modifier = n_key_modifier(1 << 6);
    /// Scroll Lock が入っている。
    pub const SCROLL: n_key_modifier = n_key_modifier(1 << 7);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_key_modifier = n_key_modifier(255);
    pub const fn contains(self, other: n_key_modifier) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_key_modifier {
    type Output = n_key_modifier;
    fn bitor(self, o: n_key_modifier) -> n_key_modifier {
        n_key_modifier(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_key_modifier {
    type Output = n_key_modifier;
    fn bitand(self, o: n_key_modifier) -> n_key_modifier {
        n_key_modifier(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_key_modifier {
    fn bitor_assign(&mut self, o: n_key_modifier) {
        self.0 |= o.0;
    }
}
pub const N_KEY_MODIFIER_SHIFT: n_key_modifier = n_key_modifier::SHIFT;
pub const N_KEY_MODIFIER_CTRL: n_key_modifier = n_key_modifier::CTRL;
pub const N_KEY_MODIFIER_ALT: n_key_modifier = n_key_modifier::ALT;
pub const N_KEY_MODIFIER_SUPER: n_key_modifier = n_key_modifier::SUPER;
pub const N_KEY_MODIFIER_CAPS: n_key_modifier = n_key_modifier::CAPS;
pub const N_KEY_MODIFIER_RIGHT_ALT: n_key_modifier = n_key_modifier::RIGHT_ALT;
pub const N_KEY_MODIFIER_NUM: n_key_modifier = n_key_modifier::NUM;
pub const N_KEY_MODIFIER_SCROLL: n_key_modifier = n_key_modifier::SCROLL;
/// line_read の選び。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_line_options(pub u32);
impl n_line_options {
    /// 字ごとに '*' を見せ、行を履歴に入れない。
    pub const SECRET: n_line_options = n_line_options(1 << 0);
    /// この版の定義が知る bit の全部。
    pub const KNOWN: n_line_options = n_line_options(1);
    pub const fn contains(self, other: n_line_options) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for n_line_options {
    type Output = n_line_options;
    fn bitor(self, o: n_line_options) -> n_line_options {
        n_line_options(self.0 | o.0)
    }
}
impl core::ops::BitAnd for n_line_options {
    type Output = n_line_options;
    fn bitand(self, o: n_line_options) -> n_line_options {
        n_line_options(self.0 & o.0)
    }
}
impl core::ops::BitOrAssign for n_line_options {
    fn bitor_assign(&mut self, o: n_line_options) {
        self.0 |= o.0;
    }
}
pub const N_LINE_OPTIONS_SECRET: n_line_options = n_line_options::SECRET;
/// Tab の補い：line のカーソル（byte の位置）の前の語に足す文字を insert にコピーし、全部の byte の数を返す。収まらなければ
/// 何も足さない。候補を自分で端末に書いてよい：line_read は後で案内と行を書き直す。
pub type n_line_complete = unsafe extern "C" fn(*mut core::ffi::c_void, *const u8, usize, usize, *mut u8, usize) -> usize;
/// 字に訳したキー（key_translate の答え）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_key_text {
    /// 字の符号位置か、窓の事象のキーの値。
    pub key: u32,
    /// アプリが読む修飾（shift、ctrl、alt、super）。AltGr の字を出した時は alt を落とす。
    pub modifiers: n_key_modifier,
}
impl Default for n_key_text {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_key_text>() == 8);
const _: () = assert!(core::mem::offset_of!(n_key_text, key) == 0);
const _: () = assert!(core::mem::offset_of!(n_key_text, modifiers) == 4);
unsafe extern "C" {
    /// handle がこのアプリの、端末へつながる流れか。
    pub fn n_terminal(handle: n_handle) -> u8;
    /// handle がつながる端末の今の大きさ。端末へつながらなければ wrong_kind。
    pub fn n_terminal_size(handle: n_handle, grid: *mut n_terminal_grid) -> n_result;
    /// 端末の Ctrl+C の知らせを受けるチャネル。無ければ not_found。
    pub fn n_interrupts(result: *mut n_channel) -> n_result;
    /// 端末の Ctrl+C の知らせを待たずに全部受け取る。一つでもあれば真。
    pub fn n_interrupts_take() -> u8;
    /// Ctrl+C を自分で扱う間を、知らせを送る者（シェル）に言う：引き受けている間、シェルはこのアプリを止める代わりに知らせを
    /// 送る。入れ子にでき、数が 0 と 1 の間を動く時だけ知らせのチャネルへ 1 byte（1 は引き受け、0 は返し）を送る。
    pub fn n_interrupts_claim();
    /// interrupts_claim を一つ返す。
    pub fn n_interrupts_release();
    /// コンソールを文として読む：押下ごとに、それを打ったキーボードの配列の字か、動かすキーの端末の並びになる。書いた byte の
    /// 数を返す。キーが無ければ not_ready。
    pub fn n_console_receive(console: n_console, text: *mut u8, text_capacity: usize) -> n_result;
    /// 字に訳したキー key（字の符号位置か、窓の事象のキーの値）と修飾の端末（xterm）の byte を bytes にコピーし、全部の byte の
    /// 数（16 以下）を返す：字は UTF-8（Ctrl は制御文字に、Alt は ESC を前に）、動かすキーと機能キーは制御の並び。端末の形の
    /// 無いキーは 0。
    pub fn n_key_vt_bytes(key: u32, modifiers: n_key_modifier, bytes: *mut u8, bytes_capacity: usize) -> n_result;
    /// 押したキーを字にする。キーが字になるのはここだけで、窓の事象と端末の読みもこれを通る。usage は上の 16 bit が HID の
    /// usage page、下の 16 bit が usage（0 は鍵の無い字だけの入力で、字は text）、layout は打った装置の配列の番号（窓の事象と
    /// 端末の鍵の記録の layout。知らない番号は US の配列）、modifiers は押している修飾とロック。
    pub fn n_key_translate(usage: u32, text: u32, layout: u32, modifiers: n_key_modifier, key: *mut n_key_text) -> n_result;
    /// 行を一つ読んで line にコピーし、行の byte の数を返す。端末なら字を返して見せ、編集のキーと履歴を受け、カーソルは字の升で
    /// 動く。行は line の容量まで。入力の終わり（空の行で Ctrl+D）は closed、Ctrl+C（interrupts の知らせ）は行を捨てて
    /// cancelled。complete は Tab の補い（無ければ Tab は空白）。
    pub fn n_line_read(prompt: *const u8, prompt_bytes: usize, line: *mut u8, line_capacity: usize, options: n_line_options, complete: Option<n_line_complete>, context: *mut core::ffi::c_void) -> n_result;
    /// line_read の履歴の index 番目の行（古い順）を line にコピーし、全部の byte の数を返す。終わりの先は not_found。
    pub fn n_line_history(index: usize, line: *mut u8, line_capacity: usize) -> n_result;
}

// ---- thread ----

/// スレッドの入口。戻るとスレッドが終わる。
pub type n_thread_main = unsafe extern "C" fn(*mut core::ffi::c_void);
/// スレッドの今。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_thread_status(pub u32);
impl n_thread_status {
    pub const RUNNABLE: n_thread_status = n_thread_status(0);
    /// 眠り、待ち、止める呼び出しの中。
    pub const WAITING: n_thread_status = n_thread_status(1);
    pub const ENDED: n_thread_status = n_thread_status(2);
}
pub const N_THREAD_STATUS_RUNNABLE: n_thread_status = n_thread_status::RUNNABLE;
pub const N_THREAD_STATUS_WAITING: n_thread_status = n_thread_status::WAITING;
pub const N_THREAD_STATUS_ENDED: n_thread_status = n_thread_status::ENDED;
/// 公平の級の重みの既定で、アプリのスレッドが持てる上限（重みは 1 から）。
pub const N_SCHEDULE_WEIGHT_DEFAULT: u32 = 1024;
/// スケジュールの級。
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct n_schedule(pub u32);
impl n_schedule {
    /// 欲しがるスレッドの間で、重みに比べた CPU の割合。
    pub const FAIR: n_schedule = n_schedule(0);
    /// 周期ごとの仕事（画面のコマ、音の塊）。起きると公平の級のどれより先に走る。
    pub const DEADLINE: n_schedule = n_schedule(1);
}
pub const N_SCHEDULE_FAIR: n_schedule = n_schedule::FAIR;
pub const N_SCHEDULE_DEADLINE: n_schedule = n_schedule::DEADLINE;
/// スレッドの実行の統計。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_thread_usage {
    /// この構造体の大きさ。Default が書く。
    pub bytes: u32,
    /// 0
    pub reserved: u32,
    pub schedule: n_schedule,
    pub reserved_1: u32,
    /// 使った CPU の時間（ns）の累積。
    pub cpu_ns: u64,
    /// 締め切りの予約を使い切って公平の級へ落とされた回数の累積。
    pub deadline_throttles: u64,
    /// 締め切りの周期（ns）。公平の級は 0。
    pub deadline_period_ns: u64,
    /// 今の締め切りの予約（ns）。公平の級は 0。
    pub deadline_reserve_ns: u64,
}
impl Default for n_thread_usage {
    fn default() -> Self {
        // 0 はどの欄でも正しい値（整数、生のポインター、Option の関数）。
        let mut s: Self = unsafe { core::mem::zeroed() };
        s.bytes = core::mem::size_of::<Self>() as u32;
        s
    }
}
pub const N_THREAD_USAGE_FIRST_BYTES: u32 = 48;
const _: () = assert!(core::mem::size_of::<n_thread_usage>() == 48);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, bytes) == 0);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, schedule) == 8);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, reserved_1) == 12);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, cpu_ns) == 16);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, deadline_throttles) == 24);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, deadline_period_ns) == 32);
const _: () = assert!(core::mem::offset_of!(n_thread_usage, deadline_reserve_ns) == 40);
unsafe extern "C" {
    /// アプリの番地の空間とハンドルを分け合うスレッドを作り、その番号（0 でない）を返す。stack_bytes は stack の大きさの下限
    /// （0 は 256 KiB）で、頁は初めて触れた時に与えられる。数の上限は無く、番地の空間と空きの記憶が限る。
    pub fn n_thread_create(main: n_thread_main, context: *mut core::ffi::c_void, stack_bytes: usize) -> n_result;
    /// スレッドが終わるまで止まり、その記録を片付ける。
    pub fn n_thread_join(thread: u32) -> n_result;
    /// 誰も thread_join しないと言う。終わったスレッドの記録はすぐ片付く。
    pub fn n_thread_detach(thread: u32) -> n_result;
    /// 呼んだスレッドを終える（スレッドごとの変数の破棄子を走らせる）。戻らない。
    pub fn n_thread_exit() -> !;
    /// 呼んだスレッドの番号。
    pub fn n_thread_id() -> u32;
    /// 呼んだスレッドの、系のスレッドの一覧と報告での名前。31 byte を越えれば、UTF-8 の並びを割らない所で切る。
    pub fn n_thread_name(name: *const u8, name_bytes: usize) -> n_result;
    /// アプリのスレッド thread（0 は呼んだスレッド）の級：value は fair では重み、deadline では周期の ns。
    pub fn n_thread_schedule(thread: u32, schedule: n_schedule, value: u64) -> n_result;
    /// 実時間の予約の能力 capability で、スレッド thread（0 は呼んだスレッド）に締め切りの予約を与える：周期 period_ns、
    /// 一周期の上限の割合 share（65536 が CPU 一つ）、減らしても残す予約 minimum_reserve_ns（0 は既定）。
    pub fn n_thread_schedule_deadline(capability: n_capability, thread: u32, period_ns: u64, share: u32, minimum_reserve_ns: u64) -> n_result;
    /// スレッド thread（0 は呼んだスレッド）の統計。
    pub fn n_thread_stats(thread: u32, usage: *mut n_thread_usage) -> n_result;
    /// 呼んだスレッドの stack の番地の範囲 [low, high)。
    pub fn n_thread_stack_bounds(low: *mut usize, high: *mut usize) -> n_result;
    /// 番地 address の 4 byte の語が expected の間、until まで眠る。起こすのは wake_address。語が expected でなくなっていれば
    /// not_ready、アプリが止められれば stopped。
    pub fn n_wait_on_address(address: usize, expected: u32, until: u64) -> n_result;
    /// 8 byte の語の wait_on_address。同じ番地の wake_address で起きる。
    pub fn n_wait_on_address64(address: usize, expected: u64, until: u64) -> n_result;
    /// 番地 address で待つスレッドを count まで起こし（0 は全部）、起こした数を返す。
    pub fn n_wake_address(address: usize, count: u32) -> n_result;
    /// ほかのスレッドへ CPU を譲る。
    pub fn n_yield();
    /// until まで眠る。締め切りに着くと timeout で戻る。アプリが止められれば stopped。
    pub fn n_sleep_until(until: u64) -> n_result;
    /// 呼んだスレッドが今走る CPU の番号。0 が最初の CPU で、processors の detected より小さい。返った直後に別の CPU へ
    /// 移されうるので、CPU ごとの溜めを選ぶ目安にだけ使い、排他の根拠にしない。
    pub fn n_cpu_index() -> u32;
    /// 記憶の語か時計を回って待つ輪の一回ごとに呼ぶ：回って待っていると CPU に知らせる（同じ core のほかのスレッドへ実行の
    /// 資源を譲り、電力を下げうる）。止まる長さは短く、決まらない。長く待つなら wait_on_address で眠る。
    pub fn n_cpu_spin_hint();
    /// 柵：前の読み書きを全部、後の読み書きより先に記憶と装置に見せる。記憶の型（write-back、uncached と write-combining の
    /// マップ、装置の記憶）によらない。C の atomic_thread_fence は装置の記憶と write-combining のマップの順を約束しない。
    pub fn n_cpu_fence_all();
    /// 柵：前の読みを後の読みより先に。
    pub fn n_cpu_fence_reads();
    /// 柵：前の書きを後の書きより先に。
    pub fn n_cpu_fence_writes();
    /// JIT のコードのスレッドごとの変数：大きさ bytes、アラインメント align（2 の冪）のブロックを全部のスレッド（後で作る
    /// スレッドも）に作り、頭に initial をコピーして残りを 0 にし、TLS の番号（1 以上）を返す。JIT は作ったコードの TLS の
    /// ディスクリプターの 2 語目に「番号 << 32 | ブロックの中のオフセット」を、1 語目に __nos_tls_resolve の番地を置く。
    pub fn n_tls_module_create(bytes: usize, align: usize, initial: *const u8, initial_count: usize) -> n_result;
    /// 番号を使うコードを全部捨てた後に呼び、全部のスレッドのブロックを放して番号を返す。
    pub fn n_tls_module_release(number: u32) -> n_result;
}

// ---- time ----

unsafe extern "C" {
    /// 単調時計：機械が眠る間は止まる。締め切りはどれもこの時計の上にある。
    pub fn n_clock_monotonic() -> u64;
    /// 起動からの時計：眠りの間も進む。
    pub fn n_clock_boot() -> u64;
    /// 壁時計（1970-01-01T00:00:00Z からの ns）。
    pub fn n_clock_wall() -> i64;
    /// TSC の一秒の数。
    pub fn n_clock_tsc_hz() -> u64;
    /// 今から ns 後の締め切り（時計の終わりを越えれば clock_never）。
    pub fn n_clock_after(ns: u64) -> u64;
    /// 機械の地方時（RTC が持つ日付）が壁時計より進んでいる ns。zone に RTC の時間帯（UTC からの分。分からなければ 2047）を
    /// 書く：分かれば答えは −zone 分、分からなければ RTC の読みと壁時計の差、RTC が無ければ 0。
    pub fn n_clock_machine_offset(zone: *mut i32) -> i64;
    /// 壁時計か機械の地方時が、時の進みのほかに動くと受け取れる見張り。時計を見せるプログラムは、これで描き直しと分の境の
    /// 期限を置き直す。
    pub fn n_clock_watch(result: *mut n_watch) -> n_result;
}

// ---- time_zone ----

/// time_zone の index のうち、表の時間帯でなく固定の差（fixed_minutes）を指す値。
pub const N_TIME_ZONE_FIXED: u32 = 4294967295;
/// 時間帯の名の byte の数の上限（tz の一番長い名は 32 byte）。
pub const N_TIME_ZONE_NAME_MAX: u32 = 39;
/// 時間帯の名指し。表の番号はこのプロセスの中だけの値で、保存と受け渡しは名（time_zone_name）で行う。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_time_zone {
    /// 表の番号（time_zone_name_at の番号のうち、別名でない前の部分と同じ）か time_zone_fixed。
    pub index: u32,
    /// index が time_zone_fixed の時の、地方時が UTC より進んでいる分（−5999〜5999）。ほかは 0。
    pub fixed_minutes: i32,
}
impl Default for n_time_zone {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_time_zone>() == 8);
const _: () = assert!(core::mem::offset_of!(n_time_zone, index) == 0);
const _: () = assert!(core::mem::offset_of!(n_time_zone, fixed_minutes) == 4);
/// ある時の地方時の型。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_time_zone_type {
    /// 地方時が UTC より進んでいる秒。
    pub seconds: i32,
    /// seconds のうち夏時間の分（秒。負もある：tz の Europe/Dublin の冬）。標準時の差は seconds − daylight_saving。
    pub daylight_saving: i32,
    /// 夏時間の間（ISO C の tm_isdst）。
    pub daylight: u32,
    pub reserved: u32,
    /// tz の略称："JST"、"EDT"、"+09"。
    pub abbreviation: [u8; 8],
}
impl Default for n_time_zone_type {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_time_zone_type>() == 24);
const _: () = assert!(core::mem::offset_of!(n_time_zone_type, seconds) == 0);
const _: () = assert!(core::mem::offset_of!(n_time_zone_type, daylight_saving) == 4);
const _: () = assert!(core::mem::offset_of!(n_time_zone_type, daylight) == 8);
const _: () = assert!(core::mem::offset_of!(n_time_zone_type, reserved) == 12);
const _: () = assert!(core::mem::offset_of!(n_time_zone_type, abbreviation) == 16);
/// 地方時の時刻になる UTC の時刻（time_zone_instants）。
#[repr(C)]
#[derive(Copy, Clone)]
pub struct n_time_zone_local {
    /// 1、差が減った境の重なりなら 2、差が増えた境の隙間なら 0。
    pub count: u32,
    pub reserved: u32,
    /// 早い方の UTC の秒。count が 0 の時は隙間の前の差で読んだ時刻（隙間の後の時刻）で、ECMA-262 の UTC(t) の答えは
    /// いつも first。
    pub first: i64,
    /// count が 2 の時の遅い方。ほかは 0。
    pub second: i64,
}
impl Default for n_time_zone_local {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}
const _: () = assert!(core::mem::size_of::<n_time_zone_local>() == 24);
const _: () = assert!(core::mem::offset_of!(n_time_zone_local, count) == 0);
const _: () = assert!(core::mem::offset_of!(n_time_zone_local, reserved) == 4);
const _: () = assert!(core::mem::offset_of!(n_time_zone_local, first) == 8);
const _: () = assert!(core::mem::offset_of!(n_time_zone_local, second) == 16);
unsafe extern "C" {
    /// 利用者の時間帯：設定（領域 time の setting_time_zone）の tz の名か、空（自動）なら機械の地方時を分に丸めた固定の差。
    /// 設定が変わると次の呼び出しから新しい時間帯を返す。変わっていなければカーネルに入らない。設定のサービスにつながらない
    /// プロセスでは自動。
    pub fn n_time_zone_user(zone: *mut n_time_zone);
    /// tz の名の時間帯（大小を問わない。別名は先の時間帯）。
    pub fn n_time_zone_find(name: *const u8, name_bytes: usize, zone: *mut n_time_zone) -> n_result;
    /// time_zone_find が受け取る index 番目の名（表の時間帯の名、続いて別名）を name に写し、全部の byte の数を返す。終わりの
    /// 後は not_found。
    pub fn n_time_zone_name_at(index: usize, name: *mut u8, name_capacity: usize) -> n_result;
    /// 名："Asia/Tokyo"。固定の差は ECMA-402 の形 "+09:00"。
    pub fn n_time_zone_name(zone: *const n_time_zone, name: *mut u8, name_capacity: usize) -> n_result;
    /// UTC の秒 utc_seconds の時の地方時の型。
    pub fn n_time_zone_offset(zone: *const n_time_zone, utc_seconds: i64, offset: *mut n_time_zone_type) -> n_result;
    /// 地方時の秒（地方時の日付と時刻を UTC と読んだ秒）local_seconds になる UTC の秒。local_seconds は ±2^55（約 11 億年）に
    /// 寄せて読む。
    pub fn n_time_zone_instants(zone: *const n_time_zone, local_seconds: i64, instants: *mut n_time_zone_local) -> n_result;
    /// utc_seconds の後で最初に地方時の型が変わる UTC の秒。もう変わらなければ i64 の最大。
    pub fn n_time_zone_transition_after(zone: *const n_time_zone, utc_seconds: i64, result: *mut i64) -> n_result;
    /// 設定の窓の一覧の index 番目の時間帯（tz の zone1970.tab の場所の時間帯と UTC。名の順）。終わりの後は not_found。
    pub fn n_time_zone_listed(index: usize, zone: *mut n_time_zone) -> n_result;
    /// その時間帯を使う国の英語の名（", " で区切る）。一覧に無い時間帯、UTC、固定の差は 0 byte。
    pub fn n_time_zone_countries(zone: *const n_time_zone, countries: *mut u8, countries_capacity: usize) -> n_result;
}

