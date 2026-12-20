/*
** Nocturne の SQLite：VFS「nocturne」と mutex（現行 64 bit ネイティブ ABI：core/store.h・core/memory.h）。
**
** sqlite3.c と一つの翻訳単位で組む（SQLITE_OS_OTHER=1）。sqlite3.c は mutex の実装を
** SQLITE_MUTEX_NOCTURNE として空け、sqlite3DefaultMutex と sqlite3MemoryBarrier を static
** （SQLITE_PRIVATE）に宣言するので、ここで定める。
**
** - データベースと journal は N_STORE_ACCESS_READ | N_STORE_ACCESS_WRITE で開く。
**   読むだけの接続は N_STORE_ACCESS_READ で開き、読みの取引を始めるたびに開き直す。
** - 錠は N_STORE_LOCK / N_STORE_UNLOCK（n_io_call）で SQLite の錠のバイトに置く。
** - WAL の共有メモリー（xShm*）は N_STORE_SHARED（n_handle_call）で得た section を
**   n_section_map で写し、xShmUnmap で n_memory_release する。
** - 一時ファイルと SQLITE_OPEN_DELETEONCLOSE は、開いてすぐ N_STORE_REMOVE する。
*/
#include <nocturne/core.h>
#include <nocturne/core/command.h>
#include <ctype.h>
#include <stdatomic.h>
#include <stdio.h>
#include <string.h>
#include <threads.h>

#include "sqlite3.c"

#define NOCTURNE_PATH_MAX 32767
#define NOCTURNE_UNIX_EPOCH_JULIAN_MS 210866760000000LL

#define NOCTURNE_PENDING   ((uint64_t)PENDING_BYTE)
#define NOCTURNE_RESERVED  ((uint64_t)RESERVED_BYTE)
#define NOCTURNE_SHARED    ((uint64_t)SHARED_FIRST)
#define NOCTURNE_SHM_LOCKS (NOCTURNE_SHARED + SHARED_SIZE)
#define NOCTURNE_SHM_DMS   (NOCTURNE_SHM_LOCKS + SQLITE_SHM_NLOCK)

struct nocturne_shm {
  int size;
  int count;
  void **map;
};

struct nocturne_file {
  sqlite3_file base;
  n_handle handle;
  int readonly;
  int lock;
  int reserved;
  uint64_t id;
  char *path;
  struct nocturne_shm *shm;
};

static _Thread_local n_result nocturne_error;

static int nocturne_failed(n_result r, int code){
  nocturne_error = r;
  return code;
}

static n_text nocturne_text(const char *s, size_t n){
  n_text t = { .utf8_ptr = (const uint8_t *)s, .byte_len = (uint64_t)n };
  return t;
}

static n_text nocturne_cstr(const char *s){
  return nocturne_text(s, strlen(s));
}

static n_result nocturne_store_call(n_handle h, uint64_t op, uint64_t a0, uint64_t a1, uint64_t a2, uint64_t a3){
  struct n_io_sqe sqe = {
    .op = op,
    .handle = h,
    .key = 0,
    .flags = 0,
    .args = { a0, a1, a2, a3 },
  };
  return n_io_call(&sqe, NULL);
}

static int nocturne_is_drive_path(const char *p, size_t n){
  return n >= 3 && ((p[0] | 0x20) >= 'a' && (p[0] | 0x20) <= 'z') && p[1] == ':' && (p[2] == '\\' || p[2] == '/');
}

static int nocturne_ascii_ieq(const char *a, const char *b, size_t n){
  for( size_t i = 0; i < n; i++ ){
    unsigned char ca = (unsigned char)a[i];
    unsigned char cb = (unsigned char)b[i];
    if( ca >= 'A' && ca <= 'Z' ) ca += 32;
    if( cb >= 'A' && cb <= 'Z' ) cb += 32;
    if( ca != cb ) return 0;
  }
  return 1;
}

static n_result nocturne_query_path(n_handle h, char *buf, size_t cap, size_t *out_len){
  if( !h ) return -N_ERR_INVALID;
  uint64_t words[512];
  struct n_frame *frame = (struct n_frame *)words;
  n_result r = n_handle_query(h, nocturne_cstr(N_STORE_QUERY_PATH), frame, sizeof words);
  if( r < 0 ) return r;
  if( !n_frame_fits(frame, sizeof words) || !n_frame_is(frame, N_STORE_PATH_SCHEMA) ||
      frame->payload_bytes < sizeof(struct n_store_path) ){
    return -N_ERR_CORRUPT;
  }
  const struct n_store_path *sp = (const struct n_store_path *)n_frame_payload(frame);
  if( !n_frame_slice_fits(frame, sp->path, 1) ) return -N_ERR_CORRUPT;
  n_text t = n_frame_text(frame, sp->path);
  if( t.byte_len >= cap ) return -N_ERR_TOO_LARGE;
  if( t.byte_len ) memcpy(buf, t.utf8_ptr, (size_t)t.byte_len);
  buf[t.byte_len] = 0;
  if( out_len ) *out_len = (size_t)t.byte_len;
  return 0;
}

static n_result nocturne_query_info(n_handle h, uint64_t *out_id, uint64_t *out_size, int *out_is_file){
  uint64_t words[256];
  struct n_frame *frame = (struct n_frame *)words;
  n_result r = n_handle_query(h, nocturne_cstr(N_STORE_QUERY_INFO), frame, sizeof words);
  if( r < 0 ) return r;
  if( !n_frame_fits(frame, sizeof words) || !n_frame_is(frame, N_STORE_INFO_SCHEMA) ||
      frame->payload_bytes < sizeof(struct n_store_info) ){
    return -N_ERR_CORRUPT;
  }
  const struct n_store_info *info = (const struct n_store_info *)n_frame_payload(frame);
  if( out_id ) *out_id = info->node_id;
  if( out_size ) *out_size = info->size;
  if( out_is_file ){
    *out_is_file = 0;
    if( n_frame_slice_fits(frame, info->type, 1) ){
      n_text ty = n_frame_text(frame, info->type);
      if( ty.byte_len == sizeof(N_TYPE_FILE) - 1 &&
          memcmp(ty.utf8_ptr, N_TYPE_FILE, sizeof(N_TYPE_FILE) - 1) == 0 ){
        *out_is_file = 1;
      }
    }
  }
  return 0;
}

static size_t nocturne_normalize_path(const char *raw, size_t raw_len, char *out, size_t cap){
  size_t pos = 0;
  size_t prefix_len = 0;
  if( nocturne_is_drive_path(raw, raw_len) ){
    if( cap < 4 ) return 0;
    out[0] = raw[0];
    out[1] = ':';
    out[2] = '\\';
    prefix_len = 3;
    pos = 3;
  }
  const char *seg_ptr[512];
  size_t seg_len[512];
  size_t nseg = 0;
  while( pos < raw_len ){
    while( pos < raw_len && (raw[pos] == '\\' || raw[pos] == '/') ) pos++;
    if( pos >= raw_len ) break;
    size_t start = pos;
    while( pos < raw_len && raw[pos] != '\\' && raw[pos] != '/' ) pos++;
    size_t len = pos - start;
    if( len == 1 && raw[start] == '.' ) continue;
    if( len == 2 && raw[start] == '.' && raw[start + 1] == '.' ){
      if( nseg > 0 ) nseg--;
      continue;
    }
    if( nseg < 512 ){
      seg_ptr[nseg] = raw + start;
      seg_len[nseg] = len;
      nseg++;
    }
  }
  size_t out_len = prefix_len;
  for( size_t i = 0; i < nseg; i++ ){
    if( i > 0 ){
      if( out_len + 1 >= cap ) return 0;
      out[out_len++] = '\\';
    }
    if( out_len + seg_len[i] >= cap ) return 0;
    memcpy(out + out_len, seg_ptr[i], seg_len[i]);
    out_len += seg_len[i];
  }
  if( out_len < cap ) out[out_len] = 0;
  return out_len;
}

static n_result nocturne_default_base_path(char *out, size_t cap, size_t *out_len){
  const struct n_startup_frame *sf = n_process_startup();
  if( !sf ) return -N_ERR_NOT_FOUND;
  if( sf->frame && n_frame_fits(sf->frame, sf->frame_bytes) &&
      n_frame_is(sf->frame, N_COMMAND_START_SCHEMA) &&
      sf->frame->payload_bytes >= sizeof(struct n_command_start) ){
    const struct n_command_start *cs = (const struct n_command_start *)n_frame_payload(sf->frame);
    if( n_frame_slice_fits(sf->frame, cs->cwd_path, 1) && cs->cwd_path.count > 0 ){
      n_text t = n_frame_text(sf->frame, cs->cwd_path);
      if( t.byte_len < cap ){
        size_t n = nocturne_normalize_path((const char *)t.utf8_ptr, (size_t)t.byte_len, out, cap);
        if( n > 0 ){
          if( out_len ) *out_len = n;
          return 0;
        }
      }
    }
    if( cs->cwd && cs->cwd <= sf->handle_count && sf->handles ){
      if( nocturne_query_path(sf->handles[cs->cwd - 1], out, cap, out_len) >= 0 ) return 0;
    }
  }
  if( sf->program && nocturne_query_path(sf->program, out, cap, out_len) >= 0 ) return 0;
  return -N_ERR_NOT_FOUND;
}

static n_result nocturne_make_full_path(const char *raw, char *out, size_t cap, size_t *out_len){
  size_t rlen = strlen(raw);
  if( rlen == 0 ) return -N_ERR_INVALID;
  if( nocturne_is_drive_path(raw, rlen) ){
    size_t n = nocturne_normalize_path(raw, rlen, out, cap);
    if( n == 0 ) return -N_ERR_TOO_LARGE;
    if( out_len ) *out_len = n;
    return 0;
  }
  char base[4096];
  size_t blen = 0;
  if( nocturne_default_base_path(base, sizeof base, &blen) < 0 ){
    size_t n = nocturne_normalize_path(raw, rlen, out, cap);
    if( n == 0 ) return -N_ERR_TOO_LARGE;
    if( out_len ) *out_len = n;
    return 0;
  }
  char combined[NOCTURNE_PATH_MAX];
  if( blen + 1 + rlen >= sizeof combined ) return -N_ERR_TOO_LARGE;
  memcpy(combined, base, blen);
  size_t clen = blen;
  if( clen > 0 && combined[clen - 1] != '\\' ) combined[clen++] = '\\';
  memcpy(combined + clen, raw, rlen);
  clen += rlen;
  combined[clen] = 0;
  size_t n = nocturne_normalize_path(combined, clen, out, cap);
  if( n == 0 ) return -N_ERR_TOO_LARGE;
  if( out_len ) *out_len = n;
  return 0;
}

static int64_t nocturne_path_below(const char *base, size_t blen, const char *full, size_t flen){
  while( blen > 3 && base[blen - 1] == '\\' ) blen--;
  if( blen == 3 && nocturne_is_drive_path(base, blen) ){
    if( !nocturne_is_drive_path(full, flen) || !nocturne_ascii_ieq(base, full, 1) ) return -1;
    return 3;
  }
  if( flen < blen || !nocturne_ascii_ieq(base, full, blen) ) return -1;
  if( flen == blen ) return (int64_t)flen;
  if( full[blen] == '\\' ) return (int64_t)(blen + 1);
  return -1;
}

static n_result nocturne_resolve_base(const char *full, size_t flen, n_handle *out_base, const char **out_rest){
  const struct n_startup_frame *sf = n_process_startup();
  if( !sf ) return -N_ERR_NOT_FOUND;
  n_handle fixed[2] = { sf->program, sf->system };
  uint64_t total = 2 + sf->handle_count;
  n_handle best = 0;
  size_t best_len = 0;
  int64_t best_at = -1;
  char hbuf[4096];
  char hnorm[4096];
  for( uint64_t k = 0; k < total; k++ ){
    n_handle h = k < 2 ? fixed[k] : (sf->handles ? sf->handles[k - 2] : 0);
    if( !h ) continue;
    size_t hlen = 0;
    if( nocturne_query_path(h, hbuf, sizeof hbuf, &hlen) < 0 || hlen == 0 ) continue;
    size_t nlen = nocturne_normalize_path(hbuf, hlen, hnorm, sizeof hnorm);
    if( nlen == 0 ) continue;
    int64_t at = nocturne_path_below(hnorm, nlen, full, flen);
    if( at >= 0 && (!best || nlen > best_len) ){
      best = h;
      best_len = nlen;
      best_at = at;
    }
  }
  if( !best ) return -N_ERR_NOT_FOUND;
  *out_base = best;
  *out_rest = full + best_at;
  return 0;
}

/* full の親ノードを parent_access で開き、末尾の項目名を *out_name（full 内のポインター）へ返す。 */
static n_result nocturne_open_parent(const char *full, size_t flen, uint64_t parent_access,
                                     n_handle *out_parent, const char **out_name, size_t *out_name_len){
  const char *last_sep = NULL;
  for( size_t i = 0; i < flen; i++ ){
    if( full[i] == '\\' ) last_sep = full + i;
  }
  if( !last_sep || last_sep[1] == 0 ) return -N_ERR_INVALID;
  *out_name = last_sep + 1;
  *out_name_len = (size_t)((full + flen) - (last_sep + 1));
  size_t plen = (size_t)(last_sep - full);
  if( plen == 2 && full[1] == ':' ) plen = 3;

  n_handle base = 0;
  const char *rest = NULL;
  n_result r = nocturne_resolve_base(full, plen, &base, &rest);
  if( r < 0 ) return r;

  size_t rlen = (size_t)((full + plen) - rest);
  if( rlen == 0 ){
    return n_handle_duplicate(base, parent_access, out_parent);
  }
  return n_handle_open(base, nocturne_text(rest, rlen), parent_access, NULL, out_parent);
}

static n_result nocturne_open_file_path(const char *path, uint64_t access, uint64_t open_flags, n_handle *out){
  char full[NOCTURNE_PATH_MAX];
  size_t flen = 0;
  n_result r = nocturne_make_full_path(path, full, sizeof full, &flen);
  if( r < 0 ) return r;

  if( open_flags != 0 ){
    n_handle parent = 0;
    const char *leaf = NULL;
    size_t leaf_len = 0;
    r = nocturne_open_parent(full, flen, N_STORE_ACCESS_WRITE | N_STORE_ACCESS_READ, &parent, &leaf, &leaf_len);
    if( r < 0 ) return r;
    struct n_frame_build b = { 0 };
    struct n_store_open *so = (struct n_store_open *)n_frame_build_begin(&b, sizeof *so, 32);
    if( !so ){
      n_handle_close(parent);
      return -N_ERR_NO_MEMORY;
    }
    so->flags = open_flags;
    so->type = n_frame_build_text(&b, nocturne_cstr(N_TYPE_FILE));
    struct n_frame *req = NULL;
    uint64_t req_bytes = 0;
    r = n_frame_build_end(&b, N_STORE_OPEN_SCHEMA, NULL, 0, &req, &req_bytes);
    if( r >= 0 ){
      struct n_frames frames = { .params = req, .params_bytes = req_bytes };
      r = n_handle_open(parent, nocturne_text(leaf, leaf_len), access, &frames, out);
      n_free(req);
    }
    n_handle_close(parent);
    return r;
  }

  n_handle base = 0;
  const char *rest = NULL;
  r = nocturne_resolve_base(full, flen, &base, &rest);
  if( r < 0 ) return r;
  if( *rest == 0 ){
    return n_handle_duplicate(base, access, out);
  }
  return n_handle_open(base, nocturne_cstr(rest), access, NULL, out);
}

static n_result nocturne_remove_path(const char *path){
  char full[NOCTURNE_PATH_MAX];
  size_t flen = 0;
  n_result r = nocturne_make_full_path(path, full, sizeof full, &flen);
  if( r < 0 ) return r;
  n_handle parent = 0;
  const char *leaf = NULL;
  size_t leaf_len = 0;
  r = nocturne_open_parent(full, flen, N_STORE_ACCESS_WRITE, &parent, &leaf, &leaf_len);
  if( r < 0 ) return r;
  struct n_store_name arg = { .name = nocturne_text(leaf, leaf_len) };
  r = n_handle_call(parent, N_STORE_REMOVE, &arg, sizeof arg);
  n_handle_close(parent);
  return r;
}

/* ---- ファイル I/O ---- */

static n_result nocturne_claim(n_handle h, uint64_t offset, uint64_t length, int shared, int wait){
  return nocturne_store_call(h, N_STORE_LOCK, offset, length, shared ? 1 : 0, wait ? 1 : 0);
}

static n_result nocturne_release(n_handle h, uint64_t offset, uint64_t length){
  return nocturne_store_call(h, N_STORE_UNLOCK, offset, length, 0, 0);
}

static int nocturne_shm_unmap(sqlite3_file *file, int delete_flag);

static int nocturne_close(sqlite3_file *file){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r = 0;

  nocturne_shm_unmap(file, 0);
  if( f->handle ) r = n_handle_close(f->handle);
  sqlite3_free(f->path);
  f->path = 0;
  f->handle = 0;
  return r < 0 ? nocturne_failed(r, SQLITE_IOERR_CLOSE) : SQLITE_OK;
}

static int nocturne_read(sqlite3_file *file, void *buf, int amount, sqlite3_int64 offset){
  struct nocturne_file *f = (struct nocturne_file *)file;
  size_t done = 0, want = (size_t)amount;

  while( done < want ){
    n_result r = nocturne_store_call(f->handle, N_STORE_READ, (uint64_t)offset + done,
                             (uint64_t)((uint8_t *)buf + done), want - done, 0);
    if( r < 0 ) return nocturne_failed(r, SQLITE_IOERR_READ);
    if( r == 0 ){
      memset((char *)buf + done, 0, want - done);
      return SQLITE_IOERR_SHORT_READ;
    }
    done += (size_t)r;
  }
  return SQLITE_OK;
}

static int nocturne_write(sqlite3_file *file, const void *buf, int amount, sqlite3_int64 offset){
  struct nocturne_file *f = (struct nocturne_file *)file;
  size_t done = 0, want = (size_t)amount;

  while( done < want ){
    n_result r = nocturne_store_call(f->handle, N_STORE_WRITE, (uint64_t)offset + done,
                             (uint64_t)((const uint8_t *)buf + done), want - done, 0);
    if( r == -N_ERR_NO_SPACE ) return nocturne_failed(r, SQLITE_FULL);
    if( r <= 0 ) return nocturne_failed(r < 0 ? r : -N_ERR_IO, SQLITE_IOERR_WRITE);
    done += (size_t)r;
  }
  return SQLITE_OK;
}

static int nocturne_truncate(sqlite3_file *file, sqlite3_int64 size){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r = nocturne_store_call(f->handle, N_STORE_SET_SIZE, (uint64_t)size, 0, 0, 0);
  return r < 0 ? nocturne_failed(r, SQLITE_IOERR_TRUNCATE) : SQLITE_OK;
}

static int nocturne_sync(sqlite3_file *file, int flags){
  struct nocturne_file *f = (struct nocturne_file *)file;
  (void)flags;
  if( f->readonly ) return SQLITE_OK;
  n_result r = nocturne_store_call(f->handle, N_STORE_COMMIT, 0, 0, 0, 0);
  return r < 0 ? nocturne_failed(r, SQLITE_IOERR_FSYNC) : SQLITE_OK;
}

static int nocturne_file_size(sqlite3_file *file, sqlite3_int64 *size){
  struct nocturne_file *f = (struct nocturne_file *)file;
  uint64_t bytes = 0;
  n_result r = nocturne_query_info(f->handle, NULL, &bytes, NULL);
  if( r < 0 ) return nocturne_failed(r, SQLITE_IOERR_FSTAT);
  *size = (sqlite3_int64)bytes;
  return SQLITE_OK;
}

static n_result nocturne_reread(struct nocturne_file *f){
  n_handle h = 0;
  n_result r = nocturne_open_file_path(f->path, N_STORE_ACCESS_READ, 0, &h);
  if( r == -N_ERR_NOT_FOUND ) return 0;
  if( r < 0 ) return r;
  uint64_t id = 0;
  r = nocturne_query_info(h, &id, NULL, NULL);
  if( r >= 0 && id == f->id ) r = nocturne_claim(h, NOCTURNE_SHARED, SHARED_SIZE, 1, 0);
  if( r < 0 || id != f->id ){
    n_handle_close(h);
    return r < 0 ? r : 0;
  }
  n_handle_close(f->handle);
  f->handle = h;
  return 0;
}

static int nocturne_claimed(n_result r, int code){
  if( r == -N_ERR_NOT_READY ) return SQLITE_BUSY;
  return r < 0 ? nocturne_failed(r, code) : SQLITE_OK;
}

static int nocturne_lock(sqlite3_file *file, int level){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r;
  int rc;

  if( f->lock >= level ) return SQLITE_OK;
  if( level == SQLITE_LOCK_SHARED ){
    r = nocturne_claim(f->handle, NOCTURNE_PENDING, 1, 1, 0);
    if( r >= 0 ){
      r = nocturne_claim(f->handle, NOCTURNE_SHARED, SHARED_SIZE, 1, 0);
      nocturne_release(f->handle, NOCTURNE_PENDING, 1);
    }
    if( r >= 0 && f->readonly && (r = nocturne_reread(f)) < 0 ){
      nocturne_release(f->handle, NOCTURNE_SHARED, SHARED_SIZE);
    }
    if( (rc = nocturne_claimed(r, SQLITE_IOERR_RDLOCK)) != SQLITE_OK ) return rc;
    f->lock = SQLITE_LOCK_SHARED;
    return SQLITE_OK;
  }
  if( level == SQLITE_LOCK_RESERVED ){
    r = nocturne_claim(f->handle, NOCTURNE_RESERVED, 1, 0, 0);
    if( (rc = nocturne_claimed(r, SQLITE_IOERR_LOCK)) != SQLITE_OK ) return rc;
    f->reserved = 1;
    f->lock = SQLITE_LOCK_RESERVED;
    return SQLITE_OK;
  }
  if( f->lock < SQLITE_LOCK_PENDING ){
    r = nocturne_claim(f->handle, NOCTURNE_PENDING, 1, 0, 0);
    if( (rc = nocturne_claimed(r, SQLITE_IOERR_LOCK)) != SQLITE_OK ) return rc;
    f->lock = SQLITE_LOCK_PENDING;
  }
  r = nocturne_claim(f->handle, NOCTURNE_SHARED, SHARED_SIZE, 0, 0);
  if( (rc = nocturne_claimed(r, SQLITE_IOERR_LOCK)) != SQLITE_OK ) return rc;
  f->lock = SQLITE_LOCK_EXCLUSIVE;
  return SQLITE_OK;
}

static int nocturne_unlock(sqlite3_file *file, int level){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r = 0;

  if( f->lock <= level ) return SQLITE_OK;
  if( f->lock == SQLITE_LOCK_EXCLUSIVE && level == SQLITE_LOCK_SHARED ){
    r = nocturne_claim(f->handle, NOCTURNE_SHARED, SHARED_SIZE, 1, 0);
  }
  if( r >= 0 && f->lock >= SQLITE_LOCK_PENDING ) r = nocturne_release(f->handle, NOCTURNE_PENDING, 1);
  if( r >= 0 && f->reserved ){
    r = nocturne_release(f->handle, NOCTURNE_RESERVED, 1);
    f->reserved = 0;
  }
  if( r >= 0 && level == SQLITE_LOCK_NONE ) r = nocturne_release(f->handle, NOCTURNE_SHARED, SHARED_SIZE);
  if( r < 0 ) return nocturne_failed(r, SQLITE_IOERR_UNLOCK);
  f->lock = level;
  return SQLITE_OK;
}

static int nocturne_check_reserved_lock(sqlite3_file *file, int *reserved){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r;

  if( f->reserved || f->lock >= SQLITE_LOCK_PENDING ){
    *reserved = 1;
    return SQLITE_OK;
  }
  r = nocturne_claim(f->handle, NOCTURNE_RESERVED, 1, 1, 0);
  if( r == -N_ERR_NOT_READY ){
    *reserved = 1;
    return SQLITE_OK;
  }
  if( r < 0 || (r = nocturne_release(f->handle, NOCTURNE_RESERVED, 1)) < 0 ){
    return nocturne_failed(r, SQLITE_IOERR_CHECKRESERVEDLOCK);
  }
  *reserved = 0;
  return SQLITE_OK;
}

/* ---- WAL 共有メモリー ---- */

static n_result nocturne_open_shm_section(n_handle file, uint32_t region, size_t size, int create, n_handle *out){
  char key[32];
  int klen = snprintf(key, sizeof key, "sqlite-wal-%u", (unsigned)region);
  if( klen <= 0 ) return -N_ERR_INVALID;
  struct n_store_shared req = {
    .key = nocturne_text(key, (size_t)klen),
    .bytes = create ? (uint64_t)size : 0,
  };
  n_result r = n_handle_call(file, N_STORE_SHARED, &req, sizeof req);
  if( r < 0 ) return r;
  *out = (n_handle)r;
  return 0;
}

static n_result nocturne_shm_start(struct nocturne_file *f, int size){
  n_result r = nocturne_claim(f->handle, NOCTURNE_SHM_DMS, 1, 0, 0);
  if( r == -N_ERR_NOT_READY ){
    return nocturne_claim(f->handle, NOCTURNE_SHM_DMS, 1, 1, 1);
  }
  if( r < 0 ) return r;
  for( uint32_t region = 0; r >= 0; region++ ){
    n_handle sec = 0;
    n_result got = nocturne_open_shm_section(f->handle, region, (size_t)size, 0, &sec);
    if( got == -N_ERR_NOT_FOUND ) break;
    if( got < 0 ){
      r = got;
      break;
    }
    void *at = NULL;
    r = n_section_map(sec, 0, 0, (uint64_t)size, N_MEMORY_READ | N_MEMORY_WRITE, &at);
    n_handle_close(sec);
    if( r >= 0 && at ){
      memset(at, 0, (size_t)size);
      n_memory_release(0, at, (uint64_t)size);
    }
  }
  if( r >= 0 ) r = nocturne_claim(f->handle, NOCTURNE_SHM_DMS, 1, 1, 0);
  if( r < 0 ) nocturne_release(f->handle, NOCTURNE_SHM_DMS, 1);
  return r;
}

static int nocturne_shm_map(sqlite3_file *file, int region, int size, int extend, void volatile **out){
  struct nocturne_file *f = (struct nocturne_file *)file;
  struct nocturne_shm *shm = f->shm;
  n_handle sec = 0;
  n_result r;
  void *at = NULL;

  *out = 0;
  if( f->readonly ) return SQLITE_READONLY_CANTINIT;
  if( !shm ){
    if( !(shm = sqlite3MallocZero(sizeof *shm)) ) return SQLITE_IOERR_NOMEM;
    if( (r = nocturne_shm_start(f, size)) < 0 ){
      sqlite3_free(shm);
      return nocturne_failed(r, SQLITE_IOERR_SHMOPEN);
    }
    shm->size = size;
    f->shm = shm;
  }
  if( size != shm->size ) return SQLITE_IOERR_SHMSIZE;
  if( region < shm->count && shm->map[region] ){
    *out = shm->map[region];
    return SQLITE_OK;
  }
  r = nocturne_open_shm_section(f->handle, (uint32_t)region, (size_t)size, extend != 0, &sec);
  if( r == -N_ERR_NOT_FOUND ) return SQLITE_OK;
  if( r < 0 ) return nocturne_failed(r, SQLITE_IOERR_SHMMAP);
  if( region >= shm->count ){
    void **grown = sqlite3_realloc64(shm->map, sizeof *grown * (sqlite3_uint64)(region + 1));
    if( !grown ){
      n_handle_close(sec);
      return SQLITE_IOERR_NOMEM;
    }
    memset(grown + shm->count, 0, sizeof *grown * (size_t)(region + 1 - shm->count));
    shm->map = grown;
    shm->count = region + 1;
  }
  r = n_section_map(sec, 0, 0, (uint64_t)size, N_MEMORY_READ | N_MEMORY_WRITE, &at);
  n_handle_close(sec);
  if( r < 0 || !at ) return nocturne_failed(r < 0 ? r : -N_ERR_NO_MEMORY, SQLITE_IOERR_SHMMAP);
  shm->map[region] = at;
  *out = at;
  return SQLITE_OK;
}

static int nocturne_shm_lock(sqlite3_file *file, int offset, int n, int flags){
  struct nocturne_file *f = (struct nocturne_file *)file;
  uint64_t at = NOCTURNE_SHM_LOCKS + (uint64_t)offset;
  n_result r;

  if( flags & SQLITE_SHM_UNLOCK ){
    r = nocturne_release(f->handle, at, (uint64_t)n);
    return r < 0 && r != -N_ERR_INVALID ? nocturne_failed(r, SQLITE_IOERR_SHMLOCK) : SQLITE_OK;
  }
  r = nocturne_claim(f->handle, at, (uint64_t)n, (flags & SQLITE_SHM_SHARED) != 0, 0);
  return nocturne_claimed(r, SQLITE_IOERR_SHMLOCK);
}

static void nocturne_shm_barrier(sqlite3_file *file){
  (void)file;
  atomic_thread_fence(memory_order_seq_cst);
}

static int nocturne_shm_unmap(sqlite3_file *file, int delete_flag){
  struct nocturne_file *f = (struct nocturne_file *)file;
  struct nocturne_shm *shm = f->shm;

  (void)delete_flag;
  if( !shm ) return SQLITE_OK;
  for( int i = 0; i < shm->count; i++ ){
    if( shm->map[i] ) n_memory_release(0, shm->map[i], (uint64_t)shm->size);
  }
  nocturne_release(f->handle, NOCTURNE_SHM_DMS, 1);
  sqlite3_free(shm->map);
  sqlite3_free(shm);
  f->shm = 0;
  return SQLITE_OK;
}

static int nocturne_file_control(sqlite3_file *file, int op, void *arg){
  (void)file;
  (void)op;
  (void)arg;
  return SQLITE_NOTFOUND;
}

static int nocturne_device_characteristics(sqlite3_file *file){
  (void)file;
  return SQLITE_IOCAP_POWERSAFE_OVERWRITE;
}

static const sqlite3_io_methods nocturne_io = {
  .iVersion = 2,
  .xClose = nocturne_close,
  .xRead = nocturne_read,
  .xWrite = nocturne_write,
  .xTruncate = nocturne_truncate,
  .xSync = nocturne_sync,
  .xFileSize = nocturne_file_size,
  .xLock = nocturne_lock,
  .xUnlock = nocturne_unlock,
  .xCheckReservedLock = nocturne_check_reserved_lock,
  .xFileControl = nocturne_file_control,
  .xDeviceCharacteristics = nocturne_device_characteristics,
  .xShmMap = nocturne_shm_map,
  .xShmLock = nocturne_shm_lock,
  .xShmBarrier = nocturne_shm_barrier,
  .xShmUnmap = nocturne_shm_unmap,
};

static n_result nocturne_open_edit(const char *path, int flags, n_handle *h){
  uint64_t access = N_STORE_ACCESS_READ | N_STORE_ACCESS_WRITE;
  if( (flags & SQLITE_OPEN_CREATE) && (flags & SQLITE_OPEN_EXCLUSIVE) ){
    return nocturne_open_file_path(path, access, N_STORE_OPEN_CREATE | N_STORE_OPEN_NEW, h);
  }
  if( flags & SQLITE_OPEN_CREATE ){
    return nocturne_open_file_path(path, access, N_STORE_OPEN_CREATE, h);
  }
  return nocturne_open_file_path(path, access, 0, h);
}

static char *nocturne_temp_path(void){
  uint64_t number = 0;
  char folder[4096];
  size_t flen = 0;
  if( n_random((uint8_t *)&number, sizeof number) < 0 ) return 0;
  if( nocturne_default_base_path(folder, sizeof folder, &flen) < 0 ) return 0;
  return sqlite3_mprintf("%.*s\\sqlite-%016llx", (int)flen, folder, (unsigned long long)number);
}

static n_result nocturne_keep_path(struct nocturne_file *f, const char *path){
  uint64_t id = 0;
  n_result r = nocturne_query_info(f->handle, &id, NULL, NULL);
  if( r < 0 ) return r;
  f->id = id;
  f->path = sqlite3_mprintf("%s", path);
  return f->path ? 0 : -N_ERR_NO_MEMORY;
}

static int nocturne_open(sqlite3_vfs *vfs, sqlite3_filename name, sqlite3_file *file, int flags, int *out_flags){
  struct nocturne_file *f = (struct nocturne_file *)file;
  char *temp = 0;
  const char *path = name;
  n_handle h = 0;
  n_result r = 0;

  (void)vfs;
  memset(f, 0, sizeof *f);
  if( !path ){
    if( !(temp = nocturne_temp_path()) ) return SQLITE_IOERR_NOMEM;
    path = temp;
    flags |= SQLITE_OPEN_CREATE | SQLITE_OPEN_EXCLUSIVE | SQLITE_OPEN_DELETEONCLOSE;
  }
  f->readonly = (flags & SQLITE_OPEN_READONLY) != 0;
  r = f->readonly ? nocturne_open_file_path(path, N_STORE_ACCESS_READ, 0, &h)
                  : nocturne_open_edit(path, flags, &h);
  if( r == -N_ERR_DENIED && !f->readonly ){
    f->readonly = 1;
    r = nocturne_open_file_path(path, N_STORE_ACCESS_READ, 0, &h);
  }
  if( r < 0 ){
    sqlite3_free(temp);
    return nocturne_failed(r, SQLITE_CANTOPEN);
  }
  f->handle = h;
  r = 0;
  if( flags & SQLITE_OPEN_DELETEONCLOSE ) r = nocturne_remove_path(path);
  if( r >= 0 && f->readonly ) r = nocturne_keep_path(f, path);
  sqlite3_free(temp);
  if( r < 0 ){
    n_handle_close(h);
    f->handle = 0;
    sqlite3_free(f->path);
    f->path = 0;
    return nocturne_failed(r, SQLITE_CANTOPEN);
  }
  f->base.pMethods = &nocturne_io;
  if( out_flags ){
    *out_flags = f->readonly
      ? (flags & ~(SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE)) | SQLITE_OPEN_READONLY
      : flags;
  }
  return SQLITE_OK;
}

static int nocturne_delete(sqlite3_vfs *vfs, const char *path, int sync_dir){
  n_handle h = 0;
  n_result r = 0;

  (void)vfs;
  if( sync_dir ) nocturne_open_file_path(path, N_STORE_ACCESS_READ | N_STORE_ACCESS_WRITE, 0, &h);
  r = nocturne_remove_path(path);
  if( r >= 0 && h ) r = nocturne_store_call(h, N_STORE_COMMIT, 0, 0, 0, 0);
  if( h ) n_handle_close(h);
  if( r == -N_ERR_NOT_FOUND ) return SQLITE_IOERR_DELETE_NOENT;
  return r < 0 ? nocturne_failed(r, SQLITE_IOERR_DELETE) : SQLITE_OK;
}

static int nocturne_access(sqlite3_vfs *vfs, const char *path, int flags, int *out){
  n_handle h = 0;
  n_result r = nocturne_open_file_path(path, N_STORE_ACCESS_READ, 0, &h);
  (void)vfs;
  *out = 0;
  if( r == -N_ERR_NOT_FOUND || r == -N_ERR_DENIED ) return SQLITE_OK;
  if( r < 0 ) return nocturne_failed(r, SQLITE_IOERR_ACCESS);
  uint64_t size = 0;
  int is_file = 0;
  r = nocturne_query_info(h, NULL, &size, &is_file);
  n_handle_close(h);
  if( r < 0 ) return nocturne_failed(r, SQLITE_IOERR_ACCESS);
  if( flags == SQLITE_ACCESS_EXISTS ){
    *out = !is_file || size > 0;
  }else if( flags == SQLITE_ACCESS_READWRITE && is_file ){
    n_handle wh = 0;
    *out = nocturne_open_file_path(path, N_STORE_ACCESS_READ | N_STORE_ACCESS_WRITE, 0, &wh) >= 0;
    if( *out ) n_handle_close(wh);
  }else{
    *out = 1;
  }
  return SQLITE_OK;
}

static int nocturne_full_pathname(sqlite3_vfs *vfs, const char *name, int size, char *out){
  size_t len = 0;
  n_result r = nocturne_make_full_path(name, out, (size_t)size, &len);
  (void)vfs;
  if( r < 0 ) return nocturne_failed(r, SQLITE_CANTOPEN);
  return SQLITE_OK;
}

static int nocturne_randomness(sqlite3_vfs *vfs, int size, char *out){
  (void)vfs;
  return n_random((uint8_t *)out, (uint64_t)size) < 0 ? 0 : size;
}

static int nocturne_sleep(sqlite3_vfs *vfs, int microseconds){
  (void)vfs;
  n_sleep_until(n_clock_after((uint64_t)microseconds * 1000));
  return microseconds;
}

static int nocturne_current_time_int64(sqlite3_vfs *vfs, sqlite3_int64 *now){
  (void)vfs;
  *now = NOCTURNE_UNIX_EPOCH_JULIAN_MS + n_clock_wall() / 1000000;
  return SQLITE_OK;
}

static int nocturne_last_error(sqlite3_vfs *vfs, int size, char *out){
  uint8_t text[128];
  n_result n = n_result_text(nocturne_error, text, sizeof text);
  (void)vfs;
  if( n < 0 ) n = 0;
  if( size > 0 ) sqlite3_snprintf(size, out, "%.*s", (int)(n < (n_result)sizeof text ? n : (n_result)sizeof text), (const char *)text);
  return (int)-nocturne_error;
}

static sqlite3_vfs nocturne_vfs = {
  .iVersion = 2,
  .szOsFile = sizeof(struct nocturne_file),
  .mxPathname = NOCTURNE_PATH_MAX,
  .zName = "nocturne",
  .xOpen = nocturne_open,
  .xDelete = nocturne_delete,
  .xAccess = nocturne_access,
  .xFullPathname = nocturne_full_pathname,
  .xRandomness = nocturne_randomness,
  .xSleep = nocturne_sleep,
  .xGetLastError = nocturne_last_error,
  .xCurrentTimeInt64 = nocturne_current_time_int64,
};

SQLITE_API int sqlite3_os_init(void){
  return sqlite3_vfs_register(&nocturne_vfs, 1);
}

SQLITE_API int sqlite3_os_end(void){
  return SQLITE_OK;
}

/* ---- mutex ---- */

struct sqlite3_mutex {
  mtx_t mtx;
};

static sqlite3_mutex nocturne_static_mutexes[SQLITE_MUTEX_STATIC_VFS3 - SQLITE_MUTEX_STATIC_MAIN + 1];

static int nocturne_mutex_init(void){
  return SQLITE_OK;
}

static int nocturne_mutex_end(void){
  return SQLITE_OK;
}

static sqlite3_mutex *nocturne_mutex_alloc(int type){
  sqlite3_mutex *p;

  if( type == SQLITE_MUTEX_FAST || type == SQLITE_MUTEX_RECURSIVE ){
    p = sqlite3MallocZero(sizeof *p);
    if( p ) mtx_init(&p->mtx, type == SQLITE_MUTEX_RECURSIVE ? mtx_plain | mtx_recursive : mtx_plain);
    return p;
  }
#ifdef SQLITE_ENABLE_API_ARMOR
  if( type < SQLITE_MUTEX_STATIC_MAIN || type > SQLITE_MUTEX_STATIC_VFS3 ){
    (void)SQLITE_MISUSE_BKPT;
    return 0;
  }
#endif
  return &nocturne_static_mutexes[type - SQLITE_MUTEX_STATIC_MAIN];
}

static void nocturne_mutex_free(sqlite3_mutex *p){
  sqlite3_free(p);
}

static void nocturne_mutex_enter(sqlite3_mutex *p){
  mtx_lock(&p->mtx);
}

static int nocturne_mutex_try(sqlite3_mutex *p){
  return mtx_trylock(&p->mtx) == thrd_success ? SQLITE_OK : SQLITE_BUSY;
}

static void nocturne_mutex_leave(sqlite3_mutex *p){
  mtx_unlock(&p->mtx);
}

SQLITE_PRIVATE sqlite3_mutex_methods const *sqlite3DefaultMutex(void){
  static const sqlite3_mutex_methods methods = {
    .xMutexInit = nocturne_mutex_init,
    .xMutexEnd = nocturne_mutex_end,
    .xMutexAlloc = nocturne_mutex_alloc,
    .xMutexFree = nocturne_mutex_free,
    .xMutexEnter = nocturne_mutex_enter,
    .xMutexTry = nocturne_mutex_try,
    .xMutexLeave = nocturne_mutex_leave,
  };

  return &methods;
}

SQLITE_PRIVATE void sqlite3MemoryBarrier(void){
  atomic_thread_fence(memory_order_seq_cst);
}
