// ports/rust/build.py libc（scripts/rustbind.py）が ISO C と HTTP の見出しから作る。手で直さない。
use crate::prelude::*;
use super::contract::*;

pub const __STDC_VERSION_STDLIB_H__: i64 = 202311;
pub const EXIT_SUCCESS: u32 = 0;
pub const EXIT_FAILURE: u32 = 1;
pub const RAND_MAX: u32 = 2147483647;
pub const MB_CUR_MAX: u64 = 4;
pub const __STDC_VERSION_STRING_H__: i64 = 202311;
pub const __STDC_VERSION_TIME_H__: i64 = 202311;
pub const TIME_UTC: u32 = 1;
pub const TIME_MONOTONIC: u32 = 2;
pub const TIME_ACTIVE: u32 = 3;
pub const CLOCKS_PER_SEC: i64 = 1000000000;
pub const TSS_DTOR_ITERATIONS: u32 = 4;
pub const HTTP_CONTENT_ENCODING_MAX: u32 = 16;
pub const HTTP_URL_MAX: u32 = 16384;
pub const HTTP_ACCEPT_ENCODING: &[u8; 18] = b"gzip, deflate, br\0";
pub const HTTP_RESPONSE_BODY_MAX: u64 = 4294967295;
pub const EDOM: u32 = 101;
pub const ERANGE: u32 = 102;
pub const EILSEQ: u32 = 103;
pub const __STDC_VERSION_ASSERT_H__: i64 = 202311;
pub const __STDC_VERSION_FENV_H__: i64 = 202311;
pub const FE_INVALID: u32 = 1;
pub const FE_DIVBYZERO: u32 = 4;
pub const FE_OVERFLOW: u32 = 8;
pub const FE_UNDERFLOW: u32 = 16;
pub const FE_INEXACT: u32 = 32;
pub const FE_ALL_EXCEPT: u32 = 61;
pub const FE_TONEAREST: u32 = 0;
pub const FE_DOWNWARD: u32 = 1024;
pub const FE_UPWARD: u32 = 2048;
pub const FE_TOWARDZERO: u32 = 3072;
pub const __STDC_VERSION_INTTYPES_H__: i64 = 202311;
pub const PRId8: &[u8; 2] = b"d\0";
pub const PRId16: &[u8; 2] = b"d\0";
pub const PRId32: &[u8; 2] = b"d\0";
pub const PRId64: &[u8; 3] = b"ld\0";
pub const PRIdLEAST8: &[u8; 2] = b"d\0";
pub const PRIdLEAST16: &[u8; 2] = b"d\0";
pub const PRIdLEAST32: &[u8; 2] = b"d\0";
pub const PRIdLEAST64: &[u8; 3] = b"ld\0";
pub const PRIdFAST8: &[u8; 2] = b"d\0";
pub const PRIdFAST16: &[u8; 2] = b"d\0";
pub const PRIdFAST32: &[u8; 2] = b"d\0";
pub const PRIdFAST64: &[u8; 3] = b"ld\0";
pub const PRIdMAX: &[u8; 3] = b"ld\0";
pub const PRIdPTR: &[u8; 3] = b"ld\0";
pub const PRIi8: &[u8; 2] = b"i\0";
pub const PRIi16: &[u8; 2] = b"i\0";
pub const PRIi32: &[u8; 2] = b"i\0";
pub const PRIi64: &[u8; 3] = b"li\0";
pub const PRIiLEAST8: &[u8; 2] = b"i\0";
pub const PRIiLEAST16: &[u8; 2] = b"i\0";
pub const PRIiLEAST32: &[u8; 2] = b"i\0";
pub const PRIiLEAST64: &[u8; 3] = b"li\0";
pub const PRIiFAST8: &[u8; 2] = b"i\0";
pub const PRIiFAST16: &[u8; 2] = b"i\0";
pub const PRIiFAST32: &[u8; 2] = b"i\0";
pub const PRIiFAST64: &[u8; 3] = b"li\0";
pub const PRIiMAX: &[u8; 3] = b"li\0";
pub const PRIiPTR: &[u8; 3] = b"li\0";
pub const PRIo8: &[u8; 2] = b"o\0";
pub const PRIo16: &[u8; 2] = b"o\0";
pub const PRIo32: &[u8; 2] = b"o\0";
pub const PRIo64: &[u8; 3] = b"lo\0";
pub const PRIoLEAST8: &[u8; 2] = b"o\0";
pub const PRIoLEAST16: &[u8; 2] = b"o\0";
pub const PRIoLEAST32: &[u8; 2] = b"o\0";
pub const PRIoLEAST64: &[u8; 3] = b"lo\0";
pub const PRIoFAST8: &[u8; 2] = b"o\0";
pub const PRIoFAST16: &[u8; 2] = b"o\0";
pub const PRIoFAST32: &[u8; 2] = b"o\0";
pub const PRIoFAST64: &[u8; 3] = b"lo\0";
pub const PRIoMAX: &[u8; 3] = b"lo\0";
pub const PRIoPTR: &[u8; 3] = b"lo\0";
pub const PRIu8: &[u8; 2] = b"u\0";
pub const PRIu16: &[u8; 2] = b"u\0";
pub const PRIu32: &[u8; 2] = b"u\0";
pub const PRIu64: &[u8; 3] = b"lu\0";
pub const PRIuLEAST8: &[u8; 2] = b"u\0";
pub const PRIuLEAST16: &[u8; 2] = b"u\0";
pub const PRIuLEAST32: &[u8; 2] = b"u\0";
pub const PRIuLEAST64: &[u8; 3] = b"lu\0";
pub const PRIuFAST8: &[u8; 2] = b"u\0";
pub const PRIuFAST16: &[u8; 2] = b"u\0";
pub const PRIuFAST32: &[u8; 2] = b"u\0";
pub const PRIuFAST64: &[u8; 3] = b"lu\0";
pub const PRIuMAX: &[u8; 3] = b"lu\0";
pub const PRIuPTR: &[u8; 3] = b"lu\0";
pub const PRIx8: &[u8; 2] = b"x\0";
pub const PRIx16: &[u8; 2] = b"x\0";
pub const PRIx32: &[u8; 2] = b"x\0";
pub const PRIx64: &[u8; 3] = b"lx\0";
pub const PRIxLEAST8: &[u8; 2] = b"x\0";
pub const PRIxLEAST16: &[u8; 2] = b"x\0";
pub const PRIxLEAST32: &[u8; 2] = b"x\0";
pub const PRIxLEAST64: &[u8; 3] = b"lx\0";
pub const PRIxFAST8: &[u8; 2] = b"x\0";
pub const PRIxFAST16: &[u8; 2] = b"x\0";
pub const PRIxFAST32: &[u8; 2] = b"x\0";
pub const PRIxFAST64: &[u8; 3] = b"lx\0";
pub const PRIxMAX: &[u8; 3] = b"lx\0";
pub const PRIxPTR: &[u8; 3] = b"lx\0";
pub const PRIX8: &[u8; 2] = b"X\0";
pub const PRIX16: &[u8; 2] = b"X\0";
pub const PRIX32: &[u8; 2] = b"X\0";
pub const PRIX64: &[u8; 3] = b"lX\0";
pub const PRIXLEAST8: &[u8; 2] = b"X\0";
pub const PRIXLEAST16: &[u8; 2] = b"X\0";
pub const PRIXLEAST32: &[u8; 2] = b"X\0";
pub const PRIXLEAST64: &[u8; 3] = b"lX\0";
pub const PRIXFAST8: &[u8; 2] = b"X\0";
pub const PRIXFAST16: &[u8; 2] = b"X\0";
pub const PRIXFAST32: &[u8; 2] = b"X\0";
pub const PRIXFAST64: &[u8; 3] = b"lX\0";
pub const PRIXMAX: &[u8; 3] = b"lX\0";
pub const PRIXPTR: &[u8; 3] = b"lX\0";
pub const PRIb8: &[u8; 2] = b"b\0";
pub const PRIb16: &[u8; 2] = b"b\0";
pub const PRIb32: &[u8; 2] = b"b\0";
pub const PRIb64: &[u8; 3] = b"lb\0";
pub const PRIbLEAST8: &[u8; 2] = b"b\0";
pub const PRIbLEAST16: &[u8; 2] = b"b\0";
pub const PRIbLEAST32: &[u8; 2] = b"b\0";
pub const PRIbLEAST64: &[u8; 3] = b"lb\0";
pub const PRIbFAST8: &[u8; 2] = b"b\0";
pub const PRIbFAST16: &[u8; 2] = b"b\0";
pub const PRIbFAST32: &[u8; 2] = b"b\0";
pub const PRIbFAST64: &[u8; 3] = b"lb\0";
pub const PRIbMAX: &[u8; 3] = b"lb\0";
pub const PRIbPTR: &[u8; 3] = b"lb\0";
pub const PRIB8: &[u8; 2] = b"B\0";
pub const PRIB16: &[u8; 2] = b"B\0";
pub const PRIB32: &[u8; 2] = b"B\0";
pub const PRIB64: &[u8; 3] = b"lB\0";
pub const PRIBLEAST8: &[u8; 2] = b"B\0";
pub const PRIBLEAST16: &[u8; 2] = b"B\0";
pub const PRIBLEAST32: &[u8; 2] = b"B\0";
pub const PRIBLEAST64: &[u8; 3] = b"lB\0";
pub const PRIBFAST8: &[u8; 2] = b"B\0";
pub const PRIBFAST16: &[u8; 2] = b"B\0";
pub const PRIBFAST32: &[u8; 2] = b"B\0";
pub const PRIBFAST64: &[u8; 3] = b"lB\0";
pub const PRIBMAX: &[u8; 3] = b"lB\0";
pub const PRIBPTR: &[u8; 3] = b"lB\0";
pub const SCNd8: &[u8; 4] = b"hhd\0";
pub const SCNd16: &[u8; 3] = b"hd\0";
pub const SCNd32: &[u8; 2] = b"d\0";
pub const SCNd64: &[u8; 3] = b"ld\0";
pub const SCNdLEAST8: &[u8; 4] = b"hhd\0";
pub const SCNdLEAST16: &[u8; 3] = b"hd\0";
pub const SCNdLEAST32: &[u8; 2] = b"d\0";
pub const SCNdLEAST64: &[u8; 3] = b"ld\0";
pub const SCNdFAST8: &[u8; 4] = b"hhd\0";
pub const SCNdFAST16: &[u8; 3] = b"hd\0";
pub const SCNdFAST32: &[u8; 2] = b"d\0";
pub const SCNdFAST64: &[u8; 3] = b"ld\0";
pub const SCNdMAX: &[u8; 3] = b"ld\0";
pub const SCNdPTR: &[u8; 3] = b"ld\0";
pub const SCNi8: &[u8; 4] = b"hhi\0";
pub const SCNi16: &[u8; 3] = b"hi\0";
pub const SCNi32: &[u8; 2] = b"i\0";
pub const SCNi64: &[u8; 3] = b"li\0";
pub const SCNiLEAST8: &[u8; 4] = b"hhi\0";
pub const SCNiLEAST16: &[u8; 3] = b"hi\0";
pub const SCNiLEAST32: &[u8; 2] = b"i\0";
pub const SCNiLEAST64: &[u8; 3] = b"li\0";
pub const SCNiFAST8: &[u8; 4] = b"hhi\0";
pub const SCNiFAST16: &[u8; 3] = b"hi\0";
pub const SCNiFAST32: &[u8; 2] = b"i\0";
pub const SCNiFAST64: &[u8; 3] = b"li\0";
pub const SCNiMAX: &[u8; 3] = b"li\0";
pub const SCNiPTR: &[u8; 3] = b"li\0";
pub const SCNo8: &[u8; 4] = b"hho\0";
pub const SCNo16: &[u8; 3] = b"ho\0";
pub const SCNo32: &[u8; 2] = b"o\0";
pub const SCNo64: &[u8; 3] = b"lo\0";
pub const SCNoLEAST8: &[u8; 4] = b"hho\0";
pub const SCNoLEAST16: &[u8; 3] = b"ho\0";
pub const SCNoLEAST32: &[u8; 2] = b"o\0";
pub const SCNoLEAST64: &[u8; 3] = b"lo\0";
pub const SCNoFAST8: &[u8; 4] = b"hho\0";
pub const SCNoFAST16: &[u8; 3] = b"ho\0";
pub const SCNoFAST32: &[u8; 2] = b"o\0";
pub const SCNoFAST64: &[u8; 3] = b"lo\0";
pub const SCNoMAX: &[u8; 3] = b"lo\0";
pub const SCNoPTR: &[u8; 3] = b"lo\0";
pub const SCNu8: &[u8; 4] = b"hhu\0";
pub const SCNu16: &[u8; 3] = b"hu\0";
pub const SCNu32: &[u8; 2] = b"u\0";
pub const SCNu64: &[u8; 3] = b"lu\0";
pub const SCNuLEAST8: &[u8; 4] = b"hhu\0";
pub const SCNuLEAST16: &[u8; 3] = b"hu\0";
pub const SCNuLEAST32: &[u8; 2] = b"u\0";
pub const SCNuLEAST64: &[u8; 3] = b"lu\0";
pub const SCNuFAST8: &[u8; 4] = b"hhu\0";
pub const SCNuFAST16: &[u8; 3] = b"hu\0";
pub const SCNuFAST32: &[u8; 2] = b"u\0";
pub const SCNuFAST64: &[u8; 3] = b"lu\0";
pub const SCNuMAX: &[u8; 3] = b"lu\0";
pub const SCNuPTR: &[u8; 3] = b"lu\0";
pub const SCNx8: &[u8; 4] = b"hhx\0";
pub const SCNx16: &[u8; 3] = b"hx\0";
pub const SCNx32: &[u8; 2] = b"x\0";
pub const SCNx64: &[u8; 3] = b"lx\0";
pub const SCNxLEAST8: &[u8; 4] = b"hhx\0";
pub const SCNxLEAST16: &[u8; 3] = b"hx\0";
pub const SCNxLEAST32: &[u8; 2] = b"x\0";
pub const SCNxLEAST64: &[u8; 3] = b"lx\0";
pub const SCNxFAST8: &[u8; 4] = b"hhx\0";
pub const SCNxFAST16: &[u8; 3] = b"hx\0";
pub const SCNxFAST32: &[u8; 2] = b"x\0";
pub const SCNxFAST64: &[u8; 3] = b"lx\0";
pub const SCNxMAX: &[u8; 3] = b"lx\0";
pub const SCNxPTR: &[u8; 3] = b"lx\0";
pub const SCNb8: &[u8; 4] = b"hhb\0";
pub const SCNb16: &[u8; 3] = b"hb\0";
pub const SCNb32: &[u8; 2] = b"b\0";
pub const SCNb64: &[u8; 3] = b"lb\0";
pub const SCNbLEAST8: &[u8; 4] = b"hhb\0";
pub const SCNbLEAST16: &[u8; 3] = b"hb\0";
pub const SCNbLEAST32: &[u8; 2] = b"b\0";
pub const SCNbLEAST64: &[u8; 3] = b"lb\0";
pub const SCNbFAST8: &[u8; 4] = b"hhb\0";
pub const SCNbFAST16: &[u8; 3] = b"hb\0";
pub const SCNbFAST32: &[u8; 2] = b"b\0";
pub const SCNbFAST64: &[u8; 3] = b"lb\0";
pub const SCNbMAX: &[u8; 3] = b"lb\0";
pub const SCNbPTR: &[u8; 3] = b"lb\0";
pub const LC_ALL: u32 = 0;
pub const LC_COLLATE: u32 = 1;
pub const LC_CTYPE: u32 = 2;
pub const LC_MONETARY: u32 = 3;
pub const LC_NUMERIC: u32 = 4;
pub const LC_TIME: u32 = 5;
pub const FP_NAN: u32 = 0;
pub const FP_INFINITE: u32 = 1;
pub const FP_ZERO: u32 = 2;
pub const FP_SUBNORMAL: u32 = 3;
pub const FP_NORMAL: u32 = 4;
pub const FP_ILOGB0: i32 = -2147483648;
pub const FP_ILOGBNAN: i32 = -2147483648;
pub const MATH_ERRNO: u32 = 1;
pub const MATH_ERREXCEPT: u32 = 2;
pub const math_errhandling: u32 = 2;
pub const __STDC_VERSION_SETJMP_H__: i64 = 202311;
pub const SIGABRT: u32 = 1;
pub const SIGFPE: u32 = 2;
pub const SIGILL: u32 = 3;
pub const SIGINT: u32 = 4;
pub const SIGSEGV: u32 = 5;
pub const SIGTERM: u32 = 6;
pub const __STDC_VERSION_STDBIT_H__: i64 = 202311;
pub const __STDC_ENDIAN_LITTLE__: u32 = 1234;
pub const __STDC_ENDIAN_BIG__: u32 = 4321;
pub const __STDC_ENDIAN_NATIVE__: u32 = 1234;
pub const __STDC_VERSION_STDIO_H__: i64 = 202311;
pub const EOF: i32 = -1;
pub const BUFSIZ: u32 = 1024;
pub const SEEK_SET: u32 = 0;
pub const SEEK_CUR: u32 = 1;
pub const SEEK_END: u32 = 2;
pub const _IONBF: u32 = 0;
pub const _IOLBF: u32 = 1;
pub const _IOFBF: u32 = 2;
pub const FILENAME_MAX: u32 = 4096;
pub const FOPEN_MAX: u32 = 4096;
pub const L_tmpnam: u32 = 4096;
pub const TMP_MAX: u32 = 2147483647;
pub const _PRINTF_NAN_LEN_MAX: u32 = 4;
pub const __STDC_VERSION_UCHAR_H__: i64 = 202311;
pub const __STDC_VERSION_WCHAR_H__: i64 = 202311;
pub const thrd_success: u32 = 0;
pub const thrd_nomem: u32 = 1;
pub const thrd_timedout: u32 = 2;
pub const thrd_busy: u32 = 3;
pub const thrd_error: u32 = 4;
pub const mtx_plain: u32 = 1;
pub const mtx_recursive: u32 = 2;
pub const mtx_timed: u32 = 4;
pub type wchar_t = crate::c_int;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct max_align_t {
    pub __clang_max_align_nonce1: crate::c_longlong,
    pub __clang_max_align_nonce2: u128,
}
impl Default for max_align_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<max_align_t>() == 32 && ::core::mem::align_of::<max_align_t>() == 16);
pub type int_least64_t = i64;
pub type uint_least64_t = u64;
pub type int_fast64_t = i64;
pub type uint_fast64_t = u64;
pub type int_least32_t = i32;
pub type uint_least32_t = u32;
pub type int_fast32_t = i32;
pub type uint_fast32_t = u32;
pub type int_least16_t = i16;
pub type uint_least16_t = u16;
pub type int_fast16_t = i16;
pub type uint_fast16_t = u16;
pub type int_least8_t = i8;
pub type uint_least8_t = u8;
pub type int_fast8_t = i8;
pub type uint_fast8_t = u8;
pub type intmax_t = crate::c_long;
pub type uintmax_t = crate::c_ulong;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct once_flag {
    pub state: crate::c_uint,
}
impl Default for once_flag {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<once_flag>() == 4 && ::core::mem::align_of::<once_flag>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct div_t {
    pub quot: crate::c_int,
    pub rem: crate::c_int,
}
impl Default for div_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<div_t>() == 8 && ::core::mem::align_of::<div_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct ldiv_t {
    pub quot: crate::c_long,
    pub rem: crate::c_long,
}
impl Default for ldiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<ldiv_t>() == 16 && ::core::mem::align_of::<ldiv_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct lldiv_t {
    pub quot: crate::c_longlong,
    pub rem: crate::c_longlong,
}
impl Default for lldiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<lldiv_t>() == 16 && ::core::mem::align_of::<lldiv_t>() == 8);
pub type time_t = i64;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct timespec {
    pub tv_sec: time_t,
    pub tv_nsec: crate::c_long,
}
impl Default for timespec {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<timespec>() == 16 && ::core::mem::align_of::<timespec>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct tm {
    pub tm_sec: crate::c_int,
    pub tm_min: crate::c_int,
    pub tm_hour: crate::c_int,
    pub tm_mday: crate::c_int,
    pub tm_mon: crate::c_int,
    pub tm_year: crate::c_int,
    pub tm_wday: crate::c_int,
    pub tm_yday: crate::c_int,
    pub tm_isdst: crate::c_int,
}
impl Default for tm {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<tm>() == 36 && ::core::mem::align_of::<tm>() == 4);
pub type clock_t = i64;
#[repr(C)]
#[derive(Debug)]
pub struct __nocturne_thrd {
    _unused: [u8; 0],
}
pub type thrd_t = *mut __nocturne_thrd;
pub type thrd_start_t = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void) -> crate::c_int>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mtx_t {
    pub state: u32,
    pub type_: crate::c_int,
    pub owner: crate::c_int,
    pub depth: crate::c_uint,
}
impl Default for mtx_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<mtx_t>() == 16 && ::core::mem::align_of::<mtx_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct cnd_t {
    pub sequence: u32,
}
impl Default for cnd_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<cnd_t>() == 4 && ::core::mem::align_of::<cnd_t>() == 4);
pub type tss_t = crate::c_uint;
pub type tss_dtor_t = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void)>;
pub type http_transport_phase = crate::c_uint;
pub const HTTP_PHASE_NONE: http_transport_phase = 0;
pub const HTTP_PHASE_RESOLVE: http_transport_phase = 1;
pub const HTTP_PHASE_CONNECT: http_transport_phase = 2;
pub const HTTP_PHASE_TLS: http_transport_phase = 3;
pub const HTTP_PHASE_HEADER: http_transport_phase = 4;
pub const HTTP_PHASE_BODY: http_transport_phase = 5;
pub const HTTP_PHASE_DONE: http_transport_phase = 6;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_transport_timing {
    pub resolve_ms: u64,
    pub connect_ms: u64,
    pub tls_ms: u64,
    pub first_header_ms: u64,
    pub header_ms: u64,
    pub body_ms: u64,
    pub tls_io_ms: u64,
    pub tls_other_ms: u64,
    pub phase: http_transport_phase,
}
impl Default for http_transport_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_transport_timing>() == 72 && ::core::mem::align_of::<http_transport_timing>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_connection_timing {
    pub domain_lookup_start: u64,
    pub domain_lookup_end: u64,
    pub connect_start: u64,
    pub connect_end: u64,
    pub secure_connection_start: u64,
    pub protocol: [crate::c_char; 16],
}
impl Default for http_connection_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_connection_timing>() == 56 && ::core::mem::align_of::<http_connection_timing>() == 8);
pub type web_url_result = crate::c_int;
pub const WEB_URL_OOM: web_url_result = -2;
pub const WEB_URL_INVALID: web_url_result = -1;
pub const WEB_URL_OPAQUE: web_url_result = 0;
pub const WEB_URL_TUPLE: web_url_result = 1;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_target {
    pub tls: bool,
    pub port: u16,
    pub host: *mut crate::c_char,
    pub authority: *mut crate::c_char,
    pub path: *mut crate::c_char,
}
impl Default for http_target {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_target>() == 32 && ::core::mem::align_of::<http_target>() == 8);
pub type http_body_cb = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, *const crate::c_char, usize) -> crate::c_int>;
pub type http_header_cb = ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, *const crate::c_char, usize) -> crate::c_int>;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_req {
    pub method: *const crate::c_char,
    pub url: *const crate::c_char,
    pub headers: *const crate::c_char,
    pub body: *const crate::c_void,
    pub body_len: usize,
    pub timeout_ms: crate::c_int,
    pub on_body: http_body_cb,
    pub ctx: *mut crate::c_void,
    pub on_header: http_header_cb,
}
impl Default for http_req {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_req>() == 72 && ::core::mem::align_of::<http_req>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_resp {
    pub status: crate::c_int,
    pub headers: [crate::c_char; 4096],
    pub body: *mut crate::c_char,
    pub body_len: usize,
    pub error: [crate::c_char; 160],
    pub status_text: [crate::c_char; 256],
    pub headers_full: *mut crate::c_char,
    pub headers_len: usize,
    pub status_text_full: *mut crate::c_char,
}
impl Default for http_resp {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_resp>() == 4560 && ::core::mem::align_of::<http_resp>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_stream_hooks {
    pub headers: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, *const http_resp) -> crate::c_int>,
    pub upload: ::core::option::Option<unsafe extern "C" fn(*mut crate::c_void, usize, usize) -> crate::c_int>,
    pub cancel: n_handle,
}
impl Default for http_stream_hooks {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_stream_hooks>() == 24 && ::core::mem::align_of::<http_stream_hooks>() == 8);
pub type http_error_kind = crate::c_uint;
pub const HTTP_ERR_NONE: http_error_kind = 0;
pub const HTTP_ERR_DNS_TEMP: http_error_kind = 1;
pub const HTTP_ERR_DNS_NOT_FOUND: http_error_kind = 2;
pub const HTTP_ERR_CONNECT: http_error_kind = 3;
pub const HTTP_ERR_TIMEOUT: http_error_kind = 4;
pub const HTTP_ERR_RESET: http_error_kind = 5;
pub const HTTP_ERR_PROTOCOL: http_error_kind = 6;
pub const HTTP_ERR_TLS_VERIFY: http_error_kind = 7;
pub const HTTP_ERR_CANCELLED: http_error_kind = 8;
pub const HTTP_ERR_NO_MEMORY: http_error_kind = 9;
pub const HTTP_ERR_IO: http_error_kind = 10;
pub const HTTP_ERR_UNPROCESSED: http_error_kind = 11;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_transport_result {
    pub error: http_error_kind,
    pub phase: http_transport_phase,
    pub request_bytes_sent: usize,
    pub response_bytes_received: usize,
    pub reused: bool,
    pub request_unprocessed: bool,
    pub connection_id: u64,
    pub stream_id: u32,
    pub http2: bool,
    pub connection: http_connection_timing,
    pub request_start: u64,
    pub first_interim_response_start: u64,
    pub final_response_start: u64,
    pub encoded_body_size: u64,
    pub content_encoding: [crate::c_char; 16],
}
impl Default for http_transport_result {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_transport_result>() == 152 && ::core::mem::align_of::<http_transport_result>() == 8);
pub type http_cache_state = crate::c_uint;
pub const HTTP_CACHE_STATE_NONE: http_cache_state = 0;
pub const HTTP_CACHE_STATE_LOCAL: http_cache_state = 1;
pub const HTTP_CACHE_STATE_VALIDATED: http_cache_state = 2;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct http_fetch_timing {
    pub valid: bool,
    pub connection_valid: bool,
    pub timing_allow_passed: bool,
    pub redirect_same_origin: bool,
    pub navigation_redirects_exposed: bool,
    pub cache_state: u8,
    pub redirect_count: u32,
    pub start_time: u64,
    pub redirect_start: u64,
    pub redirect_end: u64,
    pub post_redirect_start: u64,
    pub connection: http_connection_timing,
    pub final_network_request_start: u64,
    pub first_interim_network_response_start: u64,
    pub final_network_response_start: u64,
    pub end_time: u64,
    pub encoded_body_size: u64,
    pub decoded_body_size: u64,
    pub content_encoding: [crate::c_char; 16],
    pub server_timing: *mut crate::c_char,
}
impl Default for http_fetch_timing {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<http_fetch_timing>() == 176 && ::core::mem::align_of::<http_fetch_timing>() == 8);
pub type fexcept_t = crate::c_ushort;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct fenv_t {
    pub x87_control: crate::c_ushort,
    pub x87_status: crate::c_ushort,
    pub mxcsr: crate::c_uint,
}
impl Default for fenv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<fenv_t>() == 8 && ::core::mem::align_of::<fenv_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct femode_t {
    pub x87_control: crate::c_ushort,
    pub mxcsr: crate::c_uint,
}
impl Default for femode_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<femode_t>() == 8 && ::core::mem::align_of::<femode_t>() == 4);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct imaxdiv_t {
    pub quot: intmax_t,
    pub rem: intmax_t,
}
impl Default for imaxdiv_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<imaxdiv_t>() == 16 && ::core::mem::align_of::<imaxdiv_t>() == 8);
pub type __nocturne_wchar_t = crate::c_int;
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct lconv {
    pub decimal_point: *mut crate::c_char,
    pub thousands_sep: *mut crate::c_char,
    pub grouping: *mut crate::c_char,
    pub mon_decimal_point: *mut crate::c_char,
    pub mon_thousands_sep: *mut crate::c_char,
    pub mon_grouping: *mut crate::c_char,
    pub positive_sign: *mut crate::c_char,
    pub negative_sign: *mut crate::c_char,
    pub currency_symbol: *mut crate::c_char,
    pub int_curr_symbol: *mut crate::c_char,
    pub frac_digits: crate::c_char,
    pub p_cs_precedes: crate::c_char,
    pub n_cs_precedes: crate::c_char,
    pub p_sep_by_space: crate::c_char,
    pub n_sep_by_space: crate::c_char,
    pub p_sign_posn: crate::c_char,
    pub n_sign_posn: crate::c_char,
    pub int_frac_digits: crate::c_char,
    pub int_p_cs_precedes: crate::c_char,
    pub int_n_cs_precedes: crate::c_char,
    pub int_p_sep_by_space: crate::c_char,
    pub int_n_sep_by_space: crate::c_char,
    pub int_p_sign_posn: crate::c_char,
    pub int_n_sign_posn: crate::c_char,
}
impl Default for lconv {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<lconv>() == 96 && ::core::mem::align_of::<lconv>() == 8);
pub type jmp_buf = [crate::c_long; 8];
pub type sig_atomic_t = crate::c_int;
pub type __n_signal_handler = ::core::option::Option<unsafe extern "C" fn(crate::c_int)>;
#[repr(C)]
#[derive(Debug)]
pub struct FILE {
    _unused: [u8; 0],
}
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct fpos_t {
    pub offset: crate::c_longlong,
}
impl Default for fpos_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<fpos_t>() == 8 && ::core::mem::align_of::<fpos_t>() == 8);
#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct mbstate_t {
    pub __value: u32,
    pub __need: crate::c_uchar,
    pub __low: crate::c_uchar,
    pub __high: crate::c_uchar,
    pub __give: crate::c_uchar,
}
impl Default for mbstate_t {
    fn default() -> Self {
        unsafe { ::core::mem::zeroed() }
    }
}
const _: () = ::core::assert!(::core::mem::size_of::<mbstate_t>() == 8 && ::core::mem::align_of::<mbstate_t>() == 4);
pub type wint_t = crate::c_int;
pub type char8_t = crate::c_uchar;
pub type char16_t = uint_least16_t;
pub type char32_t = uint_least32_t;
pub type wctype_t = crate::c_int;
pub type wctrans_t = crate::c_int;
#[repr(C)]
#[derive(Debug)]
pub struct __va_list_tag {
    _unused: [u8; 0],
}
unsafe extern "C" {
    pub fn call_once(flag: *mut once_flag, func: ::core::option::Option<unsafe extern "C" fn()>);
    pub fn malloc(n: usize) -> *mut crate::c_void;
    pub fn calloc(n: usize, m: usize) -> *mut crate::c_void;
    pub fn realloc(p: *mut crate::c_void, n: usize) -> *mut crate::c_void;
    pub fn free(p: *mut crate::c_void);
    pub fn aligned_alloc(alignment: usize, n: usize) -> *mut crate::c_void;
    pub fn free_sized(p: *mut crate::c_void, size: usize);
    pub fn free_aligned_sized(p: *mut crate::c_void, alignment: usize, size: usize);
    pub fn memalignment(p: *const crate::c_void) -> usize;
    pub fn exit(code: crate::c_int) -> !;
    pub fn _Exit(code: crate::c_int) -> !;
    pub fn abort() -> !;
    pub fn atexit(fn_: ::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub fn quick_exit(code: crate::c_int) -> !;
    pub fn at_quick_exit(fn_: ::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub fn atoi(s: *const crate::c_char) -> crate::c_int;
    pub fn atol(s: *const crate::c_char) -> crate::c_long;
    pub fn atof(s: *const crate::c_char) -> f64;
    pub fn strtol(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_long;
    pub fn strtoul(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_ulong;
    pub fn strtoll(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_longlong;
    pub fn strtoull(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> crate::c_ulonglong;
    pub fn strtod(s: *const crate::c_char, end: *mut *mut crate::c_char) -> f64;
    pub fn strfromd(s: *mut crate::c_char, n: usize, format: *const crate::c_char, fp: f64) -> crate::c_int;
    pub fn strfromf(s: *mut crate::c_char, n: usize, format: *const crate::c_char, fp: f32) -> crate::c_int;
    pub fn abs(x: crate::c_int) -> crate::c_int;
    pub fn labs(x: crate::c_long) -> crate::c_long;
    pub fn rand() -> crate::c_int;
    pub fn srand(seed: crate::c_uint);
    pub fn qsort(base: *mut crate::c_void, n: usize, size: usize, cmp: ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>);
    pub fn qsort_s(base: *mut crate::c_void, n: usize, size: usize, cmp: ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, *mut crate::c_void) -> crate::c_int>, context: *mut crate::c_void) -> crate::c_int;
    pub fn getenv(name: *const crate::c_char) -> *mut crate::c_char;
    pub fn system(cmd: *const crate::c_char) -> crate::c_int;
    pub fn strtof(s: *const crate::c_char, end: *mut *mut crate::c_char) -> f32;
    pub fn atoll(s: *const crate::c_char) -> crate::c_longlong;
    pub fn llabs(x: crate::c_longlong) -> crate::c_longlong;
    pub fn div(a: crate::c_int, b: crate::c_int) -> div_t;
    pub fn ldiv(a: crate::c_long, b: crate::c_long) -> ldiv_t;
    pub fn lldiv(a: crate::c_longlong, b: crate::c_longlong) -> lldiv_t;
    pub fn bsearch(key: *const crate::c_void, base: *const crate::c_void, n: usize, size: usize, cmp: ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>) -> *mut crate::c_void;
    pub fn mblen(s: *const crate::c_char, n: usize) -> crate::c_int;
    pub fn mbtowc(pwc: *mut wchar_t, s: *const crate::c_char, n: usize) -> crate::c_int;
    pub fn wctomb(s: *mut crate::c_char, wc: wchar_t) -> crate::c_int;
    pub fn mbstowcs(dst: *mut wchar_t, src: *const crate::c_char, n: usize) -> usize;
    pub fn wcstombs(dst: *mut crate::c_char, src: *const wchar_t, n: usize) -> usize;
    pub fn memcpy(dst: *mut crate::c_void, src: *const crate::c_void, n: usize) -> *mut crate::c_void;
    pub fn memccpy(dst: *mut crate::c_void, src: *const crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn memmove(dst: *mut crate::c_void, src: *const crate::c_void, n: usize) -> *mut crate::c_void;
    pub fn memset(dst: *mut crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn memset_explicit(dst: *mut crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn memcmp(a: *const crate::c_void, b: *const crate::c_void, n: usize) -> crate::c_int;
    pub fn memchr(s: *const crate::c_void, c: crate::c_int, n: usize) -> *mut crate::c_void;
    pub fn strlen(s: *const crate::c_char) -> usize;
    pub fn strcpy(d: *mut crate::c_char, s: *const crate::c_char) -> *mut crate::c_char;
    pub fn strncpy(d: *mut crate::c_char, s: *const crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn strcat(d: *mut crate::c_char, s: *const crate::c_char) -> *mut crate::c_char;
    pub fn strncat(d: *mut crate::c_char, s: *const crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn strcmp(a: *const crate::c_char, b: *const crate::c_char) -> crate::c_int;
    pub fn strncmp(a: *const crate::c_char, b: *const crate::c_char, n: usize) -> crate::c_int;
    pub fn strcoll(a: *const crate::c_char, b: *const crate::c_char) -> crate::c_int;
    pub fn strxfrm(d: *mut crate::c_char, s: *const crate::c_char, n: usize) -> usize;
    pub fn strchr(s: *const crate::c_char, c: crate::c_int) -> *mut crate::c_char;
    pub fn strrchr(s: *const crate::c_char, c: crate::c_int) -> *mut crate::c_char;
    pub fn strstr(h: *const crate::c_char, n: *const crate::c_char) -> *mut crate::c_char;
    pub fn strdup(s: *const crate::c_char) -> *mut crate::c_char;
    pub fn strndup(s: *const crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn strtok(s: *mut crate::c_char, delim: *const crate::c_char) -> *mut crate::c_char;
    pub fn strspn(s: *const crate::c_char, accept: *const crate::c_char) -> usize;
    pub fn strcspn(s: *const crate::c_char, reject: *const crate::c_char) -> usize;
    pub fn strpbrk(s: *const crate::c_char, accept: *const crate::c_char) -> *mut crate::c_char;
    pub fn strerror(e: crate::c_int) -> *mut crate::c_char;
    pub fn timespec_get(ts: *mut timespec, base: crate::c_int) -> crate::c_int;
    pub fn timespec_getres(ts: *mut timespec, base: crate::c_int) -> crate::c_int;
    pub fn time(t: *mut time_t) -> time_t;
    pub fn clock() -> clock_t;
    pub fn localtime(t: *const time_t) -> *mut tm;
    pub fn gmtime(t: *const time_t) -> *mut tm;
    pub fn localtime_r(t: *const time_t, result: *mut tm) -> *mut tm;
    pub fn gmtime_r(t: *const time_t, result: *mut tm) -> *mut tm;
    pub fn strftime(s: *mut crate::c_char, max: usize, fmt: *const crate::c_char, tm: *const tm) -> usize;
    pub fn mktime(tm: *mut tm) -> time_t;
    pub fn timegm(tm: *mut tm) -> time_t;
    pub fn difftime(t1: time_t, t0: time_t) -> f64;
    pub fn asctime(tm: *const tm) -> *mut crate::c_char;
    pub fn ctime(t: *const time_t) -> *mut crate::c_char;
    pub fn thrd_create(thr: *mut thrd_t, func: thrd_start_t, arg: *mut crate::c_void) -> crate::c_int;
    pub fn thrd_current() -> thrd_t;
    pub fn thrd_detach(thr: thrd_t) -> crate::c_int;
    pub fn thrd_equal(a: thrd_t, b: thrd_t) -> crate::c_int;
    pub fn thrd_exit(res: crate::c_int) -> !;
    pub fn thrd_join(thr: thrd_t, res: *mut crate::c_int) -> crate::c_int;
    pub fn thrd_sleep(duration: *const timespec, remaining: *mut timespec) -> crate::c_int;
    pub fn thrd_yield();
    pub fn mtx_init(mtx: *mut mtx_t, type_: crate::c_int) -> crate::c_int;
    pub fn mtx_destroy(mtx: *mut mtx_t);
    pub fn mtx_lock(mtx: *mut mtx_t) -> crate::c_int;
    pub fn mtx_timedlock(mtx: *mut mtx_t, ts: *const timespec) -> crate::c_int;
    pub fn mtx_trylock(mtx: *mut mtx_t) -> crate::c_int;
    pub fn mtx_unlock(mtx: *mut mtx_t) -> crate::c_int;
    pub fn cnd_init(cond: *mut cnd_t) -> crate::c_int;
    pub fn cnd_destroy(cond: *mut cnd_t);
    pub fn cnd_signal(cond: *mut cnd_t) -> crate::c_int;
    pub fn cnd_broadcast(cond: *mut cnd_t) -> crate::c_int;
    pub fn cnd_wait(cond: *mut cnd_t, mtx: *mut mtx_t) -> crate::c_int;
    pub fn cnd_timedwait(cond: *mut cnd_t, mtx: *mut mtx_t, ts: *const timespec) -> crate::c_int;
    pub fn tss_create(key: *mut tss_t, dtor: tss_dtor_t) -> crate::c_int;
    pub fn tss_delete(key: tss_t);
    pub fn tss_get(key: tss_t) -> *mut crate::c_void;
    pub fn tss_set(key: tss_t, value: *mut crate::c_void) -> crate::c_int;
    pub fn http_target_of(url: *const crate::c_char, t: *mut http_target) -> web_url_result;
    pub fn http_target_free(t: *mut http_target);
    pub fn http_request(rq: *const http_req, resp: *mut http_resp) -> crate::c_int;
    pub fn http_request_limited(rq: *const http_req, resp: *mut http_resp, body_limit: usize) -> crate::c_int;
    pub fn http_request_stream(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks) -> crate::c_int;
    pub fn http_request_stream_timed(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks, arg4: *mut http_transport_timing) -> crate::c_int;
    pub fn http_request_stream_ex(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks, arg4: *mut http_transport_timing, partition: *const crate::c_char, arg6: *mut http_transport_result) -> crate::c_int;
    pub fn http_request_h2_prior_knowledge_ex(arg0: *const http_req, arg1: *mut http_resp, arg2: usize, arg3: *const http_stream_hooks, partition: *const crate::c_char, arg5: *mut http_transport_result) -> crate::c_int;
    pub fn http_pool_clear();
    pub fn http_resp_free(resp: *mut http_resp);
    pub fn http_response_headers(resp: *const http_resp) -> *const crate::c_char;
    pub fn http_response_status_text(resp: *const http_resp) -> *const crate::c_char;
    pub fn http_header(resp: *const http_resp, name: *const crate::c_char, out: *mut crate::c_char, n: usize) -> *mut crate::c_char;
    pub fn n_errno_slot() -> *mut crate::c_int;
    pub fn __assert_failed(expression: *const crate::c_char, file: *const crate::c_char, line: crate::c_int, function: *const crate::c_char) -> !;
    pub fn feclearexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fegetexceptflag(flag: *mut fexcept_t, excepts: crate::c_int) -> crate::c_int;
    pub fn feraiseexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fesetexceptflag(flag: *const fexcept_t, excepts: crate::c_int) -> crate::c_int;
    pub fn fesetexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fetestexcept(excepts: crate::c_int) -> crate::c_int;
    pub fn fetestexceptflag(flag: *const fexcept_t, excepts: crate::c_int) -> crate::c_int;
    pub fn fegetmode(mode: *mut femode_t) -> crate::c_int;
    pub fn fesetmode(mode: *const femode_t) -> crate::c_int;
    pub fn fegetround() -> crate::c_int;
    pub fn fesetround(round: crate::c_int) -> crate::c_int;
    pub fn fegetenv(env: *mut fenv_t) -> crate::c_int;
    pub fn feholdexcept(env: *mut fenv_t) -> crate::c_int;
    pub fn fesetenv(env: *const fenv_t) -> crate::c_int;
    pub fn feupdateenv(env: *const fenv_t) -> crate::c_int;
    pub fn imaxabs(j: intmax_t) -> intmax_t;
    pub fn imaxdiv(numer: intmax_t, denom: intmax_t) -> imaxdiv_t;
    pub fn strtoimax(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> intmax_t;
    pub fn strtoumax(s: *const crate::c_char, end: *mut *mut crate::c_char, base: crate::c_int) -> uintmax_t;
    pub fn wcstoimax(s: *const __nocturne_wchar_t, end: *mut *mut __nocturne_wchar_t, base: crate::c_int) -> intmax_t;
    pub fn wcstoumax(s: *const __nocturne_wchar_t, end: *mut *mut __nocturne_wchar_t, base: crate::c_int) -> uintmax_t;
    pub fn setlocale(category: crate::c_int, locale: *const crate::c_char) -> *mut crate::c_char;
    pub fn localeconv() -> *mut lconv;
    pub fn sqrt(x: f64) -> f64;
    pub fn fabs(x: f64) -> f64;
    pub fn sin(x: f64) -> f64;
    pub fn cos(x: f64) -> f64;
    pub fn tan(x: f64) -> f64;
    pub fn atan(x: f64) -> f64;
    pub fn atan2(y: f64, x: f64) -> f64;
    pub fn asin(x: f64) -> f64;
    pub fn acos(x: f64) -> f64;
    pub fn exp(x: f64) -> f64;
    pub fn log(x: f64) -> f64;
    pub fn log10(x: f64) -> f64;
    pub fn log2(x: f64) -> f64;
    pub fn pow(x: f64, y: f64) -> f64;
    pub fn floor(x: f64) -> f64;
    pub fn ceil(x: f64) -> f64;
    pub fn round(x: f64) -> f64;
    pub fn trunc(x: f64) -> f64;
    pub fn fmod(x: f64, y: f64) -> f64;
    pub fn hypot(x: f64, y: f64) -> f64;
    pub fn sinh(x: f64) -> f64;
    pub fn cosh(x: f64) -> f64;
    pub fn tanh(x: f64) -> f64;
    pub fn erf(x: f64) -> f64;
    pub fn erfc(x: f64) -> f64;
    pub fn sqrtf(x: f32) -> f32;
    pub fn sinf(x: f32) -> f32;
    pub fn cosf(x: f32) -> f32;
    pub fn fabsf(x: f32) -> f32;
    pub fn floorf(x: f32) -> f32;
    pub fn hypotf(x: f32, y: f32) -> f32;
    pub fn sinhf(x: f32) -> f32;
    pub fn coshf(x: f32) -> f32;
    pub fn tanhf(x: f32) -> f32;
    pub fn asinhf(x: f32) -> f32;
    pub fn acoshf(x: f32) -> f32;
    pub fn atanhf(x: f32) -> f32;
    pub fn log10f(x: f32) -> f32;
    pub fn cbrtf(x: f32) -> f32;
    pub fn expm1f(x: f32) -> f32;
    pub fn log1pf(x: f32) -> f32;
    pub fn ldexp(x: f64, e: crate::c_int) -> f64;
    pub fn ldexpf(x: f32, e: crate::c_int) -> f32;
    pub fn scalbn(x: f64, e: crate::c_int) -> f64;
    pub fn frexp(x: f64, e: *mut crate::c_int) -> f64;
    pub fn ilogb(x: f64) -> crate::c_int;
    pub fn ilogbf(x: f32) -> crate::c_int;
    pub fn logb(x: f64) -> f64;
    pub fn logbf(x: f32) -> f32;
    pub fn modf(x: f64, ip: *mut f64) -> f64;
    pub fn copysign(x: f64, y: f64) -> f64;
    pub fn fmin(a: f64, b: f64) -> f64;
    pub fn fmax(a: f64, b: f64) -> f64;
    pub fn fminf(a: f32, b: f32) -> f32;
    pub fn fmaxf(a: f32, b: f32) -> f32;
    pub fn lround(x: f64) -> crate::c_long;
    pub fn exp2(x: f64) -> f64;
    pub fn cbrt(x: f64) -> f64;
    pub fn ceilf(x: f32) -> f32;
    pub fn roundf(x: f32) -> f32;
    pub fn truncf(x: f32) -> f32;
    pub fn powf(x: f32, y: f32) -> f32;
    pub fn expf(x: f32) -> f32;
    pub fn logf(x: f32) -> f32;
    pub fn tanf(x: f32) -> f32;
    pub fn atan2f(y: f32, x: f32) -> f32;
    pub fn acosf(x: f32) -> f32;
    pub fn asinf(x: f32) -> f32;
    pub fn atanf(x: f32) -> f32;
    pub fn fmodf(x: f32, y: f32) -> f32;
    pub fn lrint(x: f64) -> crate::c_long;
    pub fn lrintf(x: f32) -> crate::c_long;
    pub fn llrint(x: f64) -> crate::c_longlong;
    pub fn llrintf(x: f32) -> crate::c_longlong;
    pub fn rint(x: f64) -> f64;
    pub fn rintf(x: f32) -> f32;
    pub fn lroundf(x: f32) -> crate::c_long;
    pub fn llround(x: f64) -> crate::c_longlong;
    pub fn llroundf(x: f32) -> crate::c_longlong;
    pub fn roundeven(x: f64) -> f64;
    pub fn roundevenf(x: f32) -> f32;
    pub fn copysignf(x: f32, y: f32) -> f32;
    pub fn frexpf(x: f32, e: *mut crate::c_int) -> f32;
    pub fn log2f(x: f32) -> f32;
    pub fn exp2f(x: f32) -> f32;
    pub fn nan(tag: *const crate::c_char) -> f64;
    pub fn nanf(tag: *const crate::c_char) -> f32;
    pub fn nextafter(x: f64, y: f64) -> f64;
    pub fn nextafterf(x: f32, y: f32) -> f32;
    pub fn fma(x: f64, y: f64, z: f64) -> f64;
    pub fn fmaf(x: f32, y: f32, z: f32) -> f32;
    pub fn nearbyint(x: f64) -> f64;
    pub fn nearbyintf(x: f32) -> f32;
    pub fn expm1(x: f64) -> f64;
    pub fn log1p(x: f64) -> f64;
    pub fn acosh(x: f64) -> f64;
    pub fn asinh(x: f64) -> f64;
    pub fn atanh(x: f64) -> f64;
    pub fn setjmp(env: *mut crate::c_long) -> crate::c_int;
    pub fn longjmp(env: *mut crate::c_long, val: crate::c_int) -> !;
    pub fn signal(sig: crate::c_int, func: __n_signal_handler) -> __n_signal_handler;
    pub fn raise(sig: crate::c_int) -> crate::c_int;
    pub fn stdc_leading_zeros_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_leading_zeros_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_leading_zeros_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_leading_zeros_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_leading_zeros_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_leading_ones_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_leading_ones_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_leading_ones_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_leading_ones_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_leading_ones_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_trailing_zeros_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_trailing_zeros_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_trailing_zeros_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_trailing_zeros_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_trailing_zeros_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_trailing_ones_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_trailing_ones_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_trailing_ones_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_trailing_ones_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_trailing_ones_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_leading_zero_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_leading_zero_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_leading_zero_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_leading_zero_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_leading_zero_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_leading_one_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_leading_one_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_leading_one_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_leading_one_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_leading_one_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_trailing_zero_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_first_trailing_one_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_first_trailing_one_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_first_trailing_one_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_first_trailing_one_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_first_trailing_one_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_count_zeros_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_count_zeros_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_count_zeros_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_count_zeros_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_count_zeros_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_count_ones_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_count_ones_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_count_ones_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_count_ones_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_count_ones_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_bit_width_uc(value: crate::c_uchar) -> crate::c_uint;
    pub fn stdc_bit_width_us(value: crate::c_ushort) -> crate::c_uint;
    pub fn stdc_bit_width_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_bit_width_ul(value: crate::c_ulong) -> crate::c_uint;
    pub fn stdc_bit_width_ull(value: crate::c_ulonglong) -> crate::c_uint;
    pub fn stdc_has_single_bit_uc(value: crate::c_uchar) -> bool;
    pub fn stdc_has_single_bit_us(value: crate::c_ushort) -> bool;
    pub fn stdc_has_single_bit_ui(value: crate::c_uint) -> bool;
    pub fn stdc_has_single_bit_ul(value: crate::c_ulong) -> bool;
    pub fn stdc_has_single_bit_ull(value: crate::c_ulonglong) -> bool;
    pub fn stdc_bit_floor_uc(value: crate::c_uchar) -> crate::c_uchar;
    pub fn stdc_bit_floor_us(value: crate::c_ushort) -> crate::c_ushort;
    pub fn stdc_bit_floor_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_bit_floor_ul(value: crate::c_ulong) -> crate::c_ulong;
    pub fn stdc_bit_floor_ull(value: crate::c_ulonglong) -> crate::c_ulonglong;
    pub fn stdc_bit_ceil_uc(value: crate::c_uchar) -> crate::c_uchar;
    pub fn stdc_bit_ceil_us(value: crate::c_ushort) -> crate::c_ushort;
    pub fn stdc_bit_ceil_ui(value: crate::c_uint) -> crate::c_uint;
    pub fn stdc_bit_ceil_ul(value: crate::c_ulong) -> crate::c_ulong;
    pub fn stdc_bit_ceil_ull(value: crate::c_ulonglong) -> crate::c_ulonglong;
    pub static mut stdin: *mut FILE;
    pub static mut stdout: *mut FILE;
    pub static mut stderr: *mut FILE;
    pub fn fopen(path: *const crate::c_char, mode: *const crate::c_char) -> *mut FILE;
    pub fn freopen(path: *const crate::c_char, mode: *const crate::c_char, f: *mut FILE) -> *mut FILE;
    pub fn fclose(f: *mut FILE) -> crate::c_int;
    pub fn fread(buf: *mut crate::c_void, size: usize, n: usize, f: *mut FILE) -> usize;
    pub fn fwrite(buf: *const crate::c_void, size: usize, n: usize, f: *mut FILE) -> usize;
    pub fn fgetc(f: *mut FILE) -> crate::c_int;
    pub fn getc(f: *mut FILE) -> crate::c_int;
    pub fn getchar() -> crate::c_int;
    pub fn ungetc(c: crate::c_int, f: *mut FILE) -> crate::c_int;
    pub fn fgets(s: *mut crate::c_char, n: crate::c_int, f: *mut FILE) -> *mut crate::c_char;
    pub fn fputc(c: crate::c_int, f: *mut FILE) -> crate::c_int;
    pub fn putc(c: crate::c_int, f: *mut FILE) -> crate::c_int;
    pub fn putchar(c: crate::c_int) -> crate::c_int;
    pub fn fputs(s: *const crate::c_char, f: *mut FILE) -> crate::c_int;
    pub fn puts(s: *const crate::c_char) -> crate::c_int;
    pub fn fflush(f: *mut FILE) -> crate::c_int;
    pub fn feof(f: *mut FILE) -> crate::c_int;
    pub fn ferror(f: *mut FILE) -> crate::c_int;
    pub fn clearerr(f: *mut FILE);
    pub fn fseek(f: *mut FILE, off: crate::c_long, whence: crate::c_int) -> crate::c_int;
    pub fn ftell(f: *mut FILE) -> crate::c_long;
    pub fn rewind(f: *mut FILE);
    pub fn fgetpos(f: *mut FILE, pos: *mut fpos_t) -> crate::c_int;
    pub fn fsetpos(f: *mut FILE, pos: *const fpos_t) -> crate::c_int;
    pub fn setvbuf(f: *mut FILE, buf: *mut crate::c_char, mode: crate::c_int, size: usize) -> crate::c_int;
    pub fn setbuf(f: *mut FILE, buf: *mut crate::c_char);
    pub fn printf(fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn fprintf(f: *mut FILE, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn sprintf(buf: *mut crate::c_char, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn snprintf(buf: *mut crate::c_char, n: usize, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn vprintf(fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vfprintf(f: *mut FILE, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vsprintf(buf: *mut crate::c_char, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vsnprintf(buf: *mut crate::c_char, n: usize, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn fscanf(f: *mut FILE, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn scanf(fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn sscanf(s: *const crate::c_char, fmt: *const crate::c_char, ...) -> crate::c_int;
    pub fn vfscanf(f: *mut FILE, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vscanf(fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vsscanf(s: *const crate::c_char, fmt: *const crate::c_char, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn perror(msg: *const crate::c_char);
    pub fn remove(path: *const crate::c_char) -> crate::c_int;
    pub fn rename(from: *const crate::c_char, to: *const crate::c_char) -> crate::c_int;
    pub fn tmpfile() -> *mut FILE;
    pub fn tmpnam(s: *mut crate::c_char) -> *mut crate::c_char;
    pub fn n_stream_handle(stream: *mut FILE) -> crate::c_int;
    pub fn mbrtoc8(pc8: *mut char8_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c8rtomb(s: *mut crate::c_char, c8: char8_t, ps: *mut mbstate_t) -> usize;
    pub fn mbrtoc16(pc16: *mut char16_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c16rtomb(s: *mut crate::c_char, c16: char16_t, ps: *mut mbstate_t) -> usize;
    pub fn mbrtoc32(pc32: *mut char32_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn c32rtomb(s: *mut crate::c_char, c32: char32_t, ps: *mut mbstate_t) -> usize;
    pub fn fwprintf(f: *mut FILE, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn fwscanf(f: *mut FILE, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn swprintf(s: *mut wchar_t, n: usize, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn swscanf(s: *const wchar_t, fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn vfwprintf(f: *mut FILE, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vfwscanf(f: *mut FILE, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vswprintf(s: *mut wchar_t, n: usize, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vswscanf(s: *const wchar_t, fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vwprintf(fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn vwscanf(fmt: *const wchar_t, ap: *mut __va_list_tag) -> crate::c_int;
    pub fn wprintf(fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn wscanf(fmt: *const wchar_t, ...) -> crate::c_int;
    pub fn fgetwc(f: *mut FILE) -> wint_t;
    pub fn fgetws(s: *mut wchar_t, n: crate::c_int, f: *mut FILE) -> *mut wchar_t;
    pub fn fputwc(c: wchar_t, f: *mut FILE) -> wint_t;
    pub fn fputws(s: *const wchar_t, f: *mut FILE) -> crate::c_int;
    pub fn fwide(f: *mut FILE, mode: crate::c_int) -> crate::c_int;
    pub fn getwc(f: *mut FILE) -> wint_t;
    pub fn getwchar() -> wint_t;
    pub fn putwc(c: wchar_t, f: *mut FILE) -> wint_t;
    pub fn putwchar(c: wchar_t) -> wint_t;
    pub fn ungetwc(c: wint_t, f: *mut FILE) -> wint_t;
    pub fn wcstod(s: *const wchar_t, end: *mut *mut wchar_t) -> f64;
    pub fn wcstof(s: *const wchar_t, end: *mut *mut wchar_t) -> f32;
    pub fn wcstol(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_long;
    pub fn wcstoll(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_longlong;
    pub fn wcstoul(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_ulong;
    pub fn wcstoull(s: *const wchar_t, end: *mut *mut wchar_t, base: crate::c_int) -> crate::c_ulonglong;
    pub fn wcscpy(d: *mut wchar_t, s: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncpy(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wmemcpy(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wmemmove(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcscat(d: *mut wchar_t, s: *const wchar_t) -> *mut wchar_t;
    pub fn wcsncat(d: *mut wchar_t, s: *const wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcscmp(a: *const wchar_t, b: *const wchar_t) -> crate::c_int;
    pub fn wcscoll(a: *const wchar_t, b: *const wchar_t) -> crate::c_int;
    pub fn wcsncmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> crate::c_int;
    pub fn wcsxfrm(d: *mut wchar_t, s: *const wchar_t, n: usize) -> usize;
    pub fn wmemcmp(a: *const wchar_t, b: *const wchar_t, n: usize) -> crate::c_int;
    pub fn wcschr(s: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcscspn(s: *const wchar_t, reject: *const wchar_t) -> usize;
    pub fn wcspbrk(s: *const wchar_t, accept: *const wchar_t) -> *mut wchar_t;
    pub fn wcsrchr(s: *const wchar_t, c: wchar_t) -> *mut wchar_t;
    pub fn wcsspn(s: *const wchar_t, accept: *const wchar_t) -> usize;
    pub fn wcsstr(h: *const wchar_t, n: *const wchar_t) -> *mut wchar_t;
    pub fn wcstok(s: *mut wchar_t, delim: *const wchar_t, save: *mut *mut wchar_t) -> *mut wchar_t;
    pub fn wmemchr(s: *const wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcslen(s: *const wchar_t) -> usize;
    pub fn wmemset(s: *mut wchar_t, c: wchar_t, n: usize) -> *mut wchar_t;
    pub fn wcsftime(s: *mut wchar_t, max: usize, fmt: *const wchar_t, tm: *const tm) -> usize;
    pub fn btowc(c: crate::c_int) -> wint_t;
    pub fn wctob(c: wint_t) -> crate::c_int;
    pub fn mbsinit(ps: *const mbstate_t) -> crate::c_int;
    pub fn mbrlen(s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn mbrtowc(pwc: *mut wchar_t, s: *const crate::c_char, n: usize, ps: *mut mbstate_t) -> usize;
    pub fn wcrtomb(s: *mut crate::c_char, wc: wchar_t, ps: *mut mbstate_t) -> usize;
    pub fn mbsrtowcs(dst: *mut wchar_t, src: *mut *const crate::c_char, len: usize, ps: *mut mbstate_t) -> usize;
    pub fn wcsrtombs(dst: *mut crate::c_char, src: *mut *const wchar_t, len: usize, ps: *mut mbstate_t) -> usize;
    pub fn iswalnum(c: wint_t) -> crate::c_int;
    pub fn iswalpha(c: wint_t) -> crate::c_int;
    pub fn iswblank(c: wint_t) -> crate::c_int;
    pub fn iswcntrl(c: wint_t) -> crate::c_int;
    pub fn iswdigit(c: wint_t) -> crate::c_int;
    pub fn iswgraph(c: wint_t) -> crate::c_int;
    pub fn iswlower(c: wint_t) -> crate::c_int;
    pub fn iswprint(c: wint_t) -> crate::c_int;
    pub fn iswpunct(c: wint_t) -> crate::c_int;
    pub fn iswspace(c: wint_t) -> crate::c_int;
    pub fn iswupper(c: wint_t) -> crate::c_int;
    pub fn iswxdigit(c: wint_t) -> crate::c_int;
    pub fn iswctype(c: wint_t, type_: wctype_t) -> crate::c_int;
    pub fn wctype(name: *const crate::c_char) -> wctype_t;
    pub fn towlower(c: wint_t) -> wint_t;
    pub fn towupper(c: wint_t) -> wint_t;
    pub fn towctrans(c: wint_t, trans: wctrans_t) -> wint_t;
    pub fn wctrans(name: *const crate::c_char) -> wctrans_t;
}
pub mod signatures {
    #[allow(unused_imports)]
    use super::*;
    pub type call_once = unsafe extern "C" fn(*mut once_flag, ::core::option::Option<unsafe extern "C" fn()>);
    pub type malloc = unsafe extern "C" fn(usize) -> *mut crate::c_void;
    pub type calloc = unsafe extern "C" fn(usize, usize) -> *mut crate::c_void;
    pub type realloc = unsafe extern "C" fn(*mut crate::c_void, usize) -> *mut crate::c_void;
    pub type free = unsafe extern "C" fn(*mut crate::c_void);
    pub type aligned_alloc = unsafe extern "C" fn(usize, usize) -> *mut crate::c_void;
    pub type free_sized = unsafe extern "C" fn(*mut crate::c_void, usize);
    pub type free_aligned_sized = unsafe extern "C" fn(*mut crate::c_void, usize, usize);
    pub type memalignment = unsafe extern "C" fn(*const crate::c_void) -> usize;
    pub type exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type _Exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type abort = unsafe extern "C" fn() -> !;
    pub type atexit = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub type quick_exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type at_quick_exit = unsafe extern "C" fn(::core::option::Option<unsafe extern "C" fn()>) -> crate::c_int;
    pub type atoi = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type atol = unsafe extern "C" fn(*const crate::c_char) -> crate::c_long;
    pub type atof = unsafe extern "C" fn(*const crate::c_char) -> f64;
    pub type strtol = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_long;
    pub type strtoul = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_ulong;
    pub type strtoll = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_longlong;
    pub type strtoull = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> crate::c_ulonglong;
    pub type strtod = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char) -> f64;
    pub type strfromd = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, f64) -> crate::c_int;
    pub type strfromf = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, f32) -> crate::c_int;
    pub type abs = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type labs = unsafe extern "C" fn(crate::c_long) -> crate::c_long;
    pub type rand = unsafe extern "C" fn() -> crate::c_int;
    pub type srand = unsafe extern "C" fn(crate::c_uint);
    pub type qsort = unsafe extern "C" fn(*mut crate::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>);
    pub type qsort_s = unsafe extern "C" fn(*mut crate::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, *mut crate::c_void) -> crate::c_int>, *mut crate::c_void) -> crate::c_int;
    pub type getenv = unsafe extern "C" fn(*const crate::c_char) -> *mut crate::c_char;
    pub type system = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type strtof = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char) -> f32;
    pub type atoll = unsafe extern "C" fn(*const crate::c_char) -> crate::c_longlong;
    pub type llabs = unsafe extern "C" fn(crate::c_longlong) -> crate::c_longlong;
    pub type div = unsafe extern "C" fn(crate::c_int, crate::c_int) -> div_t;
    pub type ldiv = unsafe extern "C" fn(crate::c_long, crate::c_long) -> ldiv_t;
    pub type lldiv = unsafe extern "C" fn(crate::c_longlong, crate::c_longlong) -> lldiv_t;
    pub type bsearch = unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, usize, usize, ::core::option::Option<unsafe extern "C" fn(*const crate::c_void, *const crate::c_void) -> crate::c_int>) -> *mut crate::c_void;
    pub type mblen = unsafe extern "C" fn(*const crate::c_char, usize) -> crate::c_int;
    pub type mbtowc = unsafe extern "C" fn(*mut wchar_t, *const crate::c_char, usize) -> crate::c_int;
    pub type wctomb = unsafe extern "C" fn(*mut crate::c_char, wchar_t) -> crate::c_int;
    pub type mbstowcs = unsafe extern "C" fn(*mut wchar_t, *const crate::c_char, usize) -> usize;
    pub type wcstombs = unsafe extern "C" fn(*mut crate::c_char, *const wchar_t, usize) -> usize;
    pub type memcpy = unsafe extern "C" fn(*mut crate::c_void, *const crate::c_void, usize) -> *mut crate::c_void;
    pub type memccpy = unsafe extern "C" fn(*mut crate::c_void, *const crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type memmove = unsafe extern "C" fn(*mut crate::c_void, *const crate::c_void, usize) -> *mut crate::c_void;
    pub type memset = unsafe extern "C" fn(*mut crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type memset_explicit = unsafe extern "C" fn(*mut crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type memcmp = unsafe extern "C" fn(*const crate::c_void, *const crate::c_void, usize) -> crate::c_int;
    pub type memchr = unsafe extern "C" fn(*const crate::c_void, crate::c_int, usize) -> *mut crate::c_void;
    pub type strlen = unsafe extern "C" fn(*const crate::c_char) -> usize;
    pub type strcpy = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strncpy = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, usize) -> *mut crate::c_char;
    pub type strcat = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strncat = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, usize) -> *mut crate::c_char;
    pub type strcmp = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> crate::c_int;
    pub type strncmp = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, usize) -> crate::c_int;
    pub type strcoll = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> crate::c_int;
    pub type strxfrm = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, usize) -> usize;
    pub type strchr = unsafe extern "C" fn(*const crate::c_char, crate::c_int) -> *mut crate::c_char;
    pub type strrchr = unsafe extern "C" fn(*const crate::c_char, crate::c_int) -> *mut crate::c_char;
    pub type strstr = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strdup = unsafe extern "C" fn(*const crate::c_char) -> *mut crate::c_char;
    pub type strndup = unsafe extern "C" fn(*const crate::c_char, usize) -> *mut crate::c_char;
    pub type strtok = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strspn = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> usize;
    pub type strcspn = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> usize;
    pub type strpbrk = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> *mut crate::c_char;
    pub type strerror = unsafe extern "C" fn(crate::c_int) -> *mut crate::c_char;
    pub type timespec_get = unsafe extern "C" fn(*mut timespec, crate::c_int) -> crate::c_int;
    pub type timespec_getres = unsafe extern "C" fn(*mut timespec, crate::c_int) -> crate::c_int;
    pub type time = unsafe extern "C" fn(*mut time_t) -> time_t;
    pub type clock = unsafe extern "C" fn() -> clock_t;
    pub type localtime = unsafe extern "C" fn(*const time_t) -> *mut tm;
    pub type gmtime = unsafe extern "C" fn(*const time_t) -> *mut tm;
    pub type localtime_r = unsafe extern "C" fn(*const time_t, *mut tm) -> *mut tm;
    pub type gmtime_r = unsafe extern "C" fn(*const time_t, *mut tm) -> *mut tm;
    pub type strftime = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, *const tm) -> usize;
    pub type mktime = unsafe extern "C" fn(*mut tm) -> time_t;
    pub type timegm = unsafe extern "C" fn(*mut tm) -> time_t;
    pub type difftime = unsafe extern "C" fn(time_t, time_t) -> f64;
    pub type asctime = unsafe extern "C" fn(*const tm) -> *mut crate::c_char;
    pub type ctime = unsafe extern "C" fn(*const time_t) -> *mut crate::c_char;
    pub type thrd_create = unsafe extern "C" fn(*mut thrd_t, thrd_start_t, *mut crate::c_void) -> crate::c_int;
    pub type thrd_current = unsafe extern "C" fn() -> thrd_t;
    pub type thrd_detach = unsafe extern "C" fn(thrd_t) -> crate::c_int;
    pub type thrd_equal = unsafe extern "C" fn(thrd_t, thrd_t) -> crate::c_int;
    pub type thrd_exit = unsafe extern "C" fn(crate::c_int) -> !;
    pub type thrd_join = unsafe extern "C" fn(thrd_t, *mut crate::c_int) -> crate::c_int;
    pub type thrd_sleep = unsafe extern "C" fn(*const timespec, *mut timespec) -> crate::c_int;
    pub type thrd_yield = unsafe extern "C" fn();
    pub type mtx_init = unsafe extern "C" fn(*mut mtx_t, crate::c_int) -> crate::c_int;
    pub type mtx_destroy = unsafe extern "C" fn(*mut mtx_t);
    pub type mtx_lock = unsafe extern "C" fn(*mut mtx_t) -> crate::c_int;
    pub type mtx_timedlock = unsafe extern "C" fn(*mut mtx_t, *const timespec) -> crate::c_int;
    pub type mtx_trylock = unsafe extern "C" fn(*mut mtx_t) -> crate::c_int;
    pub type mtx_unlock = unsafe extern "C" fn(*mut mtx_t) -> crate::c_int;
    pub type cnd_init = unsafe extern "C" fn(*mut cnd_t) -> crate::c_int;
    pub type cnd_destroy = unsafe extern "C" fn(*mut cnd_t);
    pub type cnd_signal = unsafe extern "C" fn(*mut cnd_t) -> crate::c_int;
    pub type cnd_broadcast = unsafe extern "C" fn(*mut cnd_t) -> crate::c_int;
    pub type cnd_wait = unsafe extern "C" fn(*mut cnd_t, *mut mtx_t) -> crate::c_int;
    pub type cnd_timedwait = unsafe extern "C" fn(*mut cnd_t, *mut mtx_t, *const timespec) -> crate::c_int;
    pub type tss_create = unsafe extern "C" fn(*mut tss_t, tss_dtor_t) -> crate::c_int;
    pub type tss_delete = unsafe extern "C" fn(tss_t);
    pub type tss_get = unsafe extern "C" fn(tss_t) -> *mut crate::c_void;
    pub type tss_set = unsafe extern "C" fn(tss_t, *mut crate::c_void) -> crate::c_int;
    pub type http_target_of = unsafe extern "C" fn(*const crate::c_char, *mut http_target) -> web_url_result;
    pub type http_target_free = unsafe extern "C" fn(*mut http_target);
    pub type http_request = unsafe extern "C" fn(*const http_req, *mut http_resp) -> crate::c_int;
    pub type http_request_limited = unsafe extern "C" fn(*const http_req, *mut http_resp, usize) -> crate::c_int;
    pub type http_request_stream = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks) -> crate::c_int;
    pub type http_request_stream_timed = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks, *mut http_transport_timing) -> crate::c_int;
    pub type http_request_stream_ex = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks, *mut http_transport_timing, *const crate::c_char, *mut http_transport_result) -> crate::c_int;
    pub type http_request_h2_prior_knowledge_ex = unsafe extern "C" fn(*const http_req, *mut http_resp, usize, *const http_stream_hooks, *const crate::c_char, *mut http_transport_result) -> crate::c_int;
    pub type http_pool_clear = unsafe extern "C" fn();
    pub type http_resp_free = unsafe extern "C" fn(*mut http_resp);
    pub type http_response_headers = unsafe extern "C" fn(*const http_resp) -> *const crate::c_char;
    pub type http_response_status_text = unsafe extern "C" fn(*const http_resp) -> *const crate::c_char;
    pub type http_header = unsafe extern "C" fn(*const http_resp, *const crate::c_char, *mut crate::c_char, usize) -> *mut crate::c_char;
    pub type n_errno_slot = unsafe extern "C" fn() -> *mut crate::c_int;
    pub type __assert_failed = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, crate::c_int, *const crate::c_char) -> !;
    pub type feclearexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fegetexceptflag = unsafe extern "C" fn(*mut fexcept_t, crate::c_int) -> crate::c_int;
    pub type feraiseexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fesetexceptflag = unsafe extern "C" fn(*const fexcept_t, crate::c_int) -> crate::c_int;
    pub type fesetexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fetestexcept = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fetestexceptflag = unsafe extern "C" fn(*const fexcept_t, crate::c_int) -> crate::c_int;
    pub type fegetmode = unsafe extern "C" fn(*mut femode_t) -> crate::c_int;
    pub type fesetmode = unsafe extern "C" fn(*const femode_t) -> crate::c_int;
    pub type fegetround = unsafe extern "C" fn() -> crate::c_int;
    pub type fesetround = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fegetenv = unsafe extern "C" fn(*mut fenv_t) -> crate::c_int;
    pub type feholdexcept = unsafe extern "C" fn(*mut fenv_t) -> crate::c_int;
    pub type fesetenv = unsafe extern "C" fn(*const fenv_t) -> crate::c_int;
    pub type feupdateenv = unsafe extern "C" fn(*const fenv_t) -> crate::c_int;
    pub type imaxabs = unsafe extern "C" fn(intmax_t) -> intmax_t;
    pub type imaxdiv = unsafe extern "C" fn(intmax_t, intmax_t) -> imaxdiv_t;
    pub type strtoimax = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> intmax_t;
    pub type strtoumax = unsafe extern "C" fn(*const crate::c_char, *mut *mut crate::c_char, crate::c_int) -> uintmax_t;
    pub type wcstoimax = unsafe extern "C" fn(*const __nocturne_wchar_t, *mut *mut __nocturne_wchar_t, crate::c_int) -> intmax_t;
    pub type wcstoumax = unsafe extern "C" fn(*const __nocturne_wchar_t, *mut *mut __nocturne_wchar_t, crate::c_int) -> uintmax_t;
    pub type setlocale = unsafe extern "C" fn(crate::c_int, *const crate::c_char) -> *mut crate::c_char;
    pub type localeconv = unsafe extern "C" fn() -> *mut lconv;
    pub type sqrt = unsafe extern "C" fn(f64) -> f64;
    pub type fabs = unsafe extern "C" fn(f64) -> f64;
    pub type sin = unsafe extern "C" fn(f64) -> f64;
    pub type cos = unsafe extern "C" fn(f64) -> f64;
    pub type tan = unsafe extern "C" fn(f64) -> f64;
    pub type atan = unsafe extern "C" fn(f64) -> f64;
    pub type atan2 = unsafe extern "C" fn(f64, f64) -> f64;
    pub type asin = unsafe extern "C" fn(f64) -> f64;
    pub type acos = unsafe extern "C" fn(f64) -> f64;
    pub type exp = unsafe extern "C" fn(f64) -> f64;
    pub type log = unsafe extern "C" fn(f64) -> f64;
    pub type log10 = unsafe extern "C" fn(f64) -> f64;
    pub type log2 = unsafe extern "C" fn(f64) -> f64;
    pub type pow = unsafe extern "C" fn(f64, f64) -> f64;
    pub type floor = unsafe extern "C" fn(f64) -> f64;
    pub type ceil = unsafe extern "C" fn(f64) -> f64;
    pub type round = unsafe extern "C" fn(f64) -> f64;
    pub type trunc = unsafe extern "C" fn(f64) -> f64;
    pub type fmod = unsafe extern "C" fn(f64, f64) -> f64;
    pub type hypot = unsafe extern "C" fn(f64, f64) -> f64;
    pub type sinh = unsafe extern "C" fn(f64) -> f64;
    pub type cosh = unsafe extern "C" fn(f64) -> f64;
    pub type tanh = unsafe extern "C" fn(f64) -> f64;
    pub type erf = unsafe extern "C" fn(f64) -> f64;
    pub type erfc = unsafe extern "C" fn(f64) -> f64;
    pub type sqrtf = unsafe extern "C" fn(f32) -> f32;
    pub type sinf = unsafe extern "C" fn(f32) -> f32;
    pub type cosf = unsafe extern "C" fn(f32) -> f32;
    pub type fabsf = unsafe extern "C" fn(f32) -> f32;
    pub type floorf = unsafe extern "C" fn(f32) -> f32;
    pub type hypotf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type sinhf = unsafe extern "C" fn(f32) -> f32;
    pub type coshf = unsafe extern "C" fn(f32) -> f32;
    pub type tanhf = unsafe extern "C" fn(f32) -> f32;
    pub type asinhf = unsafe extern "C" fn(f32) -> f32;
    pub type acoshf = unsafe extern "C" fn(f32) -> f32;
    pub type atanhf = unsafe extern "C" fn(f32) -> f32;
    pub type log10f = unsafe extern "C" fn(f32) -> f32;
    pub type cbrtf = unsafe extern "C" fn(f32) -> f32;
    pub type expm1f = unsafe extern "C" fn(f32) -> f32;
    pub type log1pf = unsafe extern "C" fn(f32) -> f32;
    pub type ldexp = unsafe extern "C" fn(f64, crate::c_int) -> f64;
    pub type ldexpf = unsafe extern "C" fn(f32, crate::c_int) -> f32;
    pub type scalbn = unsafe extern "C" fn(f64, crate::c_int) -> f64;
    pub type frexp = unsafe extern "C" fn(f64, *mut crate::c_int) -> f64;
    pub type ilogb = unsafe extern "C" fn(f64) -> crate::c_int;
    pub type ilogbf = unsafe extern "C" fn(f32) -> crate::c_int;
    pub type logb = unsafe extern "C" fn(f64) -> f64;
    pub type logbf = unsafe extern "C" fn(f32) -> f32;
    pub type modf = unsafe extern "C" fn(f64, *mut f64) -> f64;
    pub type copysign = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmin = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fmax = unsafe extern "C" fn(f64, f64) -> f64;
    pub type fminf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fmaxf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type lround = unsafe extern "C" fn(f64) -> crate::c_long;
    pub type exp2 = unsafe extern "C" fn(f64) -> f64;
    pub type cbrt = unsafe extern "C" fn(f64) -> f64;
    pub type ceilf = unsafe extern "C" fn(f32) -> f32;
    pub type roundf = unsafe extern "C" fn(f32) -> f32;
    pub type truncf = unsafe extern "C" fn(f32) -> f32;
    pub type powf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type expf = unsafe extern "C" fn(f32) -> f32;
    pub type logf = unsafe extern "C" fn(f32) -> f32;
    pub type tanf = unsafe extern "C" fn(f32) -> f32;
    pub type atan2f = unsafe extern "C" fn(f32, f32) -> f32;
    pub type acosf = unsafe extern "C" fn(f32) -> f32;
    pub type asinf = unsafe extern "C" fn(f32) -> f32;
    pub type atanf = unsafe extern "C" fn(f32) -> f32;
    pub type fmodf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type lrint = unsafe extern "C" fn(f64) -> crate::c_long;
    pub type lrintf = unsafe extern "C" fn(f32) -> crate::c_long;
    pub type llrint = unsafe extern "C" fn(f64) -> crate::c_longlong;
    pub type llrintf = unsafe extern "C" fn(f32) -> crate::c_longlong;
    pub type rint = unsafe extern "C" fn(f64) -> f64;
    pub type rintf = unsafe extern "C" fn(f32) -> f32;
    pub type lroundf = unsafe extern "C" fn(f32) -> crate::c_long;
    pub type llround = unsafe extern "C" fn(f64) -> crate::c_longlong;
    pub type llroundf = unsafe extern "C" fn(f32) -> crate::c_longlong;
    pub type roundeven = unsafe extern "C" fn(f64) -> f64;
    pub type roundevenf = unsafe extern "C" fn(f32) -> f32;
    pub type copysignf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type frexpf = unsafe extern "C" fn(f32, *mut crate::c_int) -> f32;
    pub type log2f = unsafe extern "C" fn(f32) -> f32;
    pub type exp2f = unsafe extern "C" fn(f32) -> f32;
    pub type nan = unsafe extern "C" fn(*const crate::c_char) -> f64;
    pub type nanf = unsafe extern "C" fn(*const crate::c_char) -> f32;
    pub type nextafter = unsafe extern "C" fn(f64, f64) -> f64;
    pub type nextafterf = unsafe extern "C" fn(f32, f32) -> f32;
    pub type fma = unsafe extern "C" fn(f64, f64, f64) -> f64;
    pub type fmaf = unsafe extern "C" fn(f32, f32, f32) -> f32;
    pub type nearbyint = unsafe extern "C" fn(f64) -> f64;
    pub type nearbyintf = unsafe extern "C" fn(f32) -> f32;
    pub type expm1 = unsafe extern "C" fn(f64) -> f64;
    pub type log1p = unsafe extern "C" fn(f64) -> f64;
    pub type acosh = unsafe extern "C" fn(f64) -> f64;
    pub type asinh = unsafe extern "C" fn(f64) -> f64;
    pub type atanh = unsafe extern "C" fn(f64) -> f64;
    pub type setjmp = unsafe extern "C" fn(*mut crate::c_long) -> crate::c_int;
    pub type longjmp = unsafe extern "C" fn(*mut crate::c_long, crate::c_int) -> !;
    pub type signal = unsafe extern "C" fn(crate::c_int, __n_signal_handler) -> __n_signal_handler;
    pub type raise = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type stdc_leading_zeros_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_leading_zeros_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_leading_zeros_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_leading_zeros_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_leading_zeros_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_leading_ones_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_leading_ones_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_leading_ones_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_leading_ones_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_leading_ones_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_trailing_zeros_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_trailing_zeros_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_trailing_zeros_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_trailing_zeros_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_trailing_zeros_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_trailing_ones_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_trailing_ones_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_trailing_ones_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_trailing_ones_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_trailing_ones_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_leading_zero_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_leading_zero_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_leading_zero_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_leading_zero_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_leading_zero_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_leading_one_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_leading_one_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_leading_one_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_leading_one_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_leading_one_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_trailing_zero_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_trailing_zero_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_trailing_zero_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_trailing_zero_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_trailing_zero_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_first_trailing_one_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_first_trailing_one_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_first_trailing_one_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_first_trailing_one_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_first_trailing_one_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_count_zeros_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_count_zeros_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_count_zeros_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_count_zeros_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_count_zeros_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_count_ones_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_count_ones_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_count_ones_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_count_ones_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_count_ones_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_bit_width_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uint;
    pub type stdc_bit_width_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_uint;
    pub type stdc_bit_width_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_bit_width_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_uint;
    pub type stdc_bit_width_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_uint;
    pub type stdc_has_single_bit_uc = unsafe extern "C" fn(crate::c_uchar) -> bool;
    pub type stdc_has_single_bit_us = unsafe extern "C" fn(crate::c_ushort) -> bool;
    pub type stdc_has_single_bit_ui = unsafe extern "C" fn(crate::c_uint) -> bool;
    pub type stdc_has_single_bit_ul = unsafe extern "C" fn(crate::c_ulong) -> bool;
    pub type stdc_has_single_bit_ull = unsafe extern "C" fn(crate::c_ulonglong) -> bool;
    pub type stdc_bit_floor_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uchar;
    pub type stdc_bit_floor_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_ushort;
    pub type stdc_bit_floor_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_bit_floor_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_ulong;
    pub type stdc_bit_floor_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_ulonglong;
    pub type stdc_bit_ceil_uc = unsafe extern "C" fn(crate::c_uchar) -> crate::c_uchar;
    pub type stdc_bit_ceil_us = unsafe extern "C" fn(crate::c_ushort) -> crate::c_ushort;
    pub type stdc_bit_ceil_ui = unsafe extern "C" fn(crate::c_uint) -> crate::c_uint;
    pub type stdc_bit_ceil_ul = unsafe extern "C" fn(crate::c_ulong) -> crate::c_ulong;
    pub type stdc_bit_ceil_ull = unsafe extern "C" fn(crate::c_ulonglong) -> crate::c_ulonglong;
    pub type fopen = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> *mut FILE;
    pub type freopen = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, *mut FILE) -> *mut FILE;
    pub type fclose = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type fread = unsafe extern "C" fn(*mut crate::c_void, usize, usize, *mut FILE) -> usize;
    pub type fwrite = unsafe extern "C" fn(*const crate::c_void, usize, usize, *mut FILE) -> usize;
    pub type fgetc = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type getc = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type getchar = unsafe extern "C" fn() -> crate::c_int;
    pub type ungetc = unsafe extern "C" fn(crate::c_int, *mut FILE) -> crate::c_int;
    pub type fgets = unsafe extern "C" fn(*mut crate::c_char, crate::c_int, *mut FILE) -> *mut crate::c_char;
    pub type fputc = unsafe extern "C" fn(crate::c_int, *mut FILE) -> crate::c_int;
    pub type putc = unsafe extern "C" fn(crate::c_int, *mut FILE) -> crate::c_int;
    pub type putchar = unsafe extern "C" fn(crate::c_int) -> crate::c_int;
    pub type fputs = unsafe extern "C" fn(*const crate::c_char, *mut FILE) -> crate::c_int;
    pub type puts = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type fflush = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type feof = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type ferror = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type clearerr = unsafe extern "C" fn(*mut FILE);
    pub type fseek = unsafe extern "C" fn(*mut FILE, crate::c_long, crate::c_int) -> crate::c_int;
    pub type ftell = unsafe extern "C" fn(*mut FILE) -> crate::c_long;
    pub type rewind = unsafe extern "C" fn(*mut FILE);
    pub type fgetpos = unsafe extern "C" fn(*mut FILE, *mut fpos_t) -> crate::c_int;
    pub type fsetpos = unsafe extern "C" fn(*mut FILE, *const fpos_t) -> crate::c_int;
    pub type setvbuf = unsafe extern "C" fn(*mut FILE, *mut crate::c_char, crate::c_int, usize) -> crate::c_int;
    pub type setbuf = unsafe extern "C" fn(*mut FILE, *mut crate::c_char);
    pub type printf = unsafe extern "C" fn(*const crate::c_char, ...) -> crate::c_int;
    pub type fprintf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, ...) -> crate::c_int;
    pub type sprintf = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, ...) -> crate::c_int;
    pub type snprintf = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, ...) -> crate::c_int;
    pub type vprintf = unsafe extern "C" fn(*const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vfprintf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vsprintf = unsafe extern "C" fn(*mut crate::c_char, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vsnprintf = unsafe extern "C" fn(*mut crate::c_char, usize, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type fscanf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, ...) -> crate::c_int;
    pub type scanf = unsafe extern "C" fn(*const crate::c_char, ...) -> crate::c_int;
    pub type sscanf = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, ...) -> crate::c_int;
    pub type vfscanf = unsafe extern "C" fn(*mut FILE, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vscanf = unsafe extern "C" fn(*const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type vsscanf = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char, *mut __va_list_tag) -> crate::c_int;
    pub type perror = unsafe extern "C" fn(*const crate::c_char);
    pub type remove = unsafe extern "C" fn(*const crate::c_char) -> crate::c_int;
    pub type rename = unsafe extern "C" fn(*const crate::c_char, *const crate::c_char) -> crate::c_int;
    pub type tmpfile = unsafe extern "C" fn() -> *mut FILE;
    pub type tmpnam = unsafe extern "C" fn(*mut crate::c_char) -> *mut crate::c_char;
    pub type n_stream_handle = unsafe extern "C" fn(*mut FILE) -> crate::c_int;
    pub type mbrtoc8 = unsafe extern "C" fn(*mut char8_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type c8rtomb = unsafe extern "C" fn(*mut crate::c_char, char8_t, *mut mbstate_t) -> usize;
    pub type mbrtoc16 = unsafe extern "C" fn(*mut char16_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type c16rtomb = unsafe extern "C" fn(*mut crate::c_char, char16_t, *mut mbstate_t) -> usize;
    pub type mbrtoc32 = unsafe extern "C" fn(*mut char32_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type c32rtomb = unsafe extern "C" fn(*mut crate::c_char, char32_t, *mut mbstate_t) -> usize;
    pub type fwprintf = unsafe extern "C" fn(*mut FILE, *const wchar_t, ...) -> crate::c_int;
    pub type fwscanf = unsafe extern "C" fn(*mut FILE, *const wchar_t, ...) -> crate::c_int;
    pub type swprintf = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, ...) -> crate::c_int;
    pub type swscanf = unsafe extern "C" fn(*const wchar_t, *const wchar_t, ...) -> crate::c_int;
    pub type vfwprintf = unsafe extern "C" fn(*mut FILE, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vfwscanf = unsafe extern "C" fn(*mut FILE, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vswprintf = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vswscanf = unsafe extern "C" fn(*const wchar_t, *const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vwprintf = unsafe extern "C" fn(*const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type vwscanf = unsafe extern "C" fn(*const wchar_t, *mut __va_list_tag) -> crate::c_int;
    pub type wprintf = unsafe extern "C" fn(*const wchar_t, ...) -> crate::c_int;
    pub type wscanf = unsafe extern "C" fn(*const wchar_t, ...) -> crate::c_int;
    pub type fgetwc = unsafe extern "C" fn(*mut FILE) -> wint_t;
    pub type fgetws = unsafe extern "C" fn(*mut wchar_t, crate::c_int, *mut FILE) -> *mut wchar_t;
    pub type fputwc = unsafe extern "C" fn(wchar_t, *mut FILE) -> wint_t;
    pub type fputws = unsafe extern "C" fn(*const wchar_t, *mut FILE) -> crate::c_int;
    pub type fwide = unsafe extern "C" fn(*mut FILE, crate::c_int) -> crate::c_int;
    pub type getwc = unsafe extern "C" fn(*mut FILE) -> wint_t;
    pub type getwchar = unsafe extern "C" fn() -> wint_t;
    pub type putwc = unsafe extern "C" fn(wchar_t, *mut FILE) -> wint_t;
    pub type putwchar = unsafe extern "C" fn(wchar_t) -> wint_t;
    pub type ungetwc = unsafe extern "C" fn(wint_t, *mut FILE) -> wint_t;
    pub type wcstod = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t) -> f64;
    pub type wcstof = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t) -> f32;
    pub type wcstol = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_long;
    pub type wcstoll = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_longlong;
    pub type wcstoul = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_ulong;
    pub type wcstoull = unsafe extern "C" fn(*const wchar_t, *mut *mut wchar_t, crate::c_int) -> crate::c_ulonglong;
    pub type wcscpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsncpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wmemcpy = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wmemmove = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wcscat = unsafe extern "C" fn(*mut wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsncat = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> *mut wchar_t;
    pub type wcscmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> crate::c_int;
    pub type wcscoll = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> crate::c_int;
    pub type wcsncmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t, usize) -> crate::c_int;
    pub type wcsxfrm = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, usize) -> usize;
    pub type wmemcmp = unsafe extern "C" fn(*const wchar_t, *const wchar_t, usize) -> crate::c_int;
    pub type wcschr = unsafe extern "C" fn(*const wchar_t, wchar_t) -> *mut wchar_t;
    pub type wcscspn = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> usize;
    pub type wcspbrk = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcsrchr = unsafe extern "C" fn(*const wchar_t, wchar_t) -> *mut wchar_t;
    pub type wcsspn = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> usize;
    pub type wcsstr = unsafe extern "C" fn(*const wchar_t, *const wchar_t) -> *mut wchar_t;
    pub type wcstok = unsafe extern "C" fn(*mut wchar_t, *const wchar_t, *mut *mut wchar_t) -> *mut wchar_t;
    pub type wmemchr = unsafe extern "C" fn(*const wchar_t, wchar_t, usize) -> *mut wchar_t;
    pub type wcslen = unsafe extern "C" fn(*const wchar_t) -> usize;
    pub type wmemset = unsafe extern "C" fn(*mut wchar_t, wchar_t, usize) -> *mut wchar_t;
    pub type wcsftime = unsafe extern "C" fn(*mut wchar_t, usize, *const wchar_t, *const tm) -> usize;
    pub type btowc = unsafe extern "C" fn(crate::c_int) -> wint_t;
    pub type wctob = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type mbsinit = unsafe extern "C" fn(*const mbstate_t) -> crate::c_int;
    pub type mbrlen = unsafe extern "C" fn(*const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type mbrtowc = unsafe extern "C" fn(*mut wchar_t, *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type wcrtomb = unsafe extern "C" fn(*mut crate::c_char, wchar_t, *mut mbstate_t) -> usize;
    pub type mbsrtowcs = unsafe extern "C" fn(*mut wchar_t, *mut *const crate::c_char, usize, *mut mbstate_t) -> usize;
    pub type wcsrtombs = unsafe extern "C" fn(*mut crate::c_char, *mut *const wchar_t, usize, *mut mbstate_t) -> usize;
    pub type iswalnum = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswalpha = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswblank = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswcntrl = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswdigit = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswgraph = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswlower = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswprint = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswpunct = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswspace = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswupper = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswxdigit = unsafe extern "C" fn(wint_t) -> crate::c_int;
    pub type iswctype = unsafe extern "C" fn(wint_t, wctype_t) -> crate::c_int;
    pub type wctype = unsafe extern "C" fn(*const crate::c_char) -> wctype_t;
    pub type towlower = unsafe extern "C" fn(wint_t) -> wint_t;
    pub type towupper = unsafe extern "C" fn(wint_t) -> wint_t;
    pub type towctrans = unsafe extern "C" fn(wint_t, wctrans_t) -> wint_t;
    pub type wctrans = unsafe extern "C" fn(*const crate::c_char) -> wctrans_t;
}
// 結ばない関数（long double は Rust に型が無い）：__iscanonicall, copysignl, fabsl, fdiml, fmaxl, fminl, ilogbl, ldexpl, logbl, scalblnl, scalbnl, sqrtl, strfroml, strtold, wcstold
