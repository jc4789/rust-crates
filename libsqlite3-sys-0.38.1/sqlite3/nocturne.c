/*
** Nocturne の SQLite：VFS「nocturne」と mutex。
**
** sqlite3.c と一つの翻訳単位で組む（SQLITE_OS_OTHER=1）。sqlite3.c は mutex の実装を
** SQLITE_MUTEX_NOCTURNE として空け、sqlite3DefaultMutex と sqlite3MemoryBarrier を static
** （SQLITE_PRIVATE）に宣言するので、ここで定める。口は中核の契約（<nocturne/core.h>）の文書と時間。パスは SQLite の
** NUL で終わる文字で、契約へは byte の数と渡す。
**
** - データベースと journal は edit で開く。一つの文書の edit のハンドルは書きかけを共有するので、
**   ほかの接続（ほかのプロセスも）の書込みをすぐ読む。読むだけの接続は read で開く。read の
**   ハンドルは開いた時に保存された版を読み続けるので、読みの取引を始めるたび（錠が無しから SHARED へ）に
**   開き直す。書き手の内容が版になるのは xSync（n_document_commit）か、ストアが取り込んだ時。
** - 錠は文書の範囲の錠（n_document_claim）で、SQLite の錠のバイト（PENDING_BYTE、RESERVED_BYTE、
**   SHARED_FIRST からの SHARED_SIZE バイト）に置く：SHARED は SHARED の範囲の共有の錠、RESERVED は RESERVED_BYTE
**   の排他の錠（読み手は続けられる）、PENDING は PENDING_BYTE の排他の錠（新しい読み手は SHARED を取る間に
**   PENDING_BYTE の共有の錠を取るので入れない）、EXCLUSIVE は SHARED の範囲の排他の錠。錠はハンドルごとなので、
**   同じプロセスの二つの接続も互いを締め出す。錠は読み書きを止めない。
** - WAL の共有のメモリー（xShm*）は、データベースの文書の共有のメモリー（n_document_memory）の region で、
**   同じ文書を EDIT で開いたどのプロセスの接続も同じ頁を写す。xShmLock の錠は SHARED の範囲の後の
**   SQLITE_SHM_NLOCK バイトの範囲の錠、その次の 1 バイトは共有のメモリーを使う接続の印（DMS）：排他で取れた
**   接続はほかにいないので、前の接続が残した中身を 0 にしてから共有へ移す。READ の接続は共有のメモリーを
**   書けないので SQLITE_READONLY_CANTINIT を返し、SQLite は WAL を自分のメモリーで読む。
** - 一時の文書と SQLITE_OPEN_DELETEONCLOSE は、開いてすぐ名前を消す。名前の消えた文書もハンドルは
**   読み書きし続け、最後のハンドルが閉じると消える。
** - SQLite の拡張の読み込みは組まない（SQLITE_OMIT_LOAD_EXTENSION）。
*/
#include <nocturne/core.h>
#include <string.h>
#include <threads.h>

#include "sqlite3.c"

/* SQLite は VFS に固定のパスの長さを求める。カーネルのパスに上限は無く、これより長い完全なパスは
   SQLITE_CANTOPEN になる。 */
#define NOCTURNE_PATH_MAX 32767

/* Unix の紀元（1970-01-01）のユリウス日を ms で */
#define NOCTURNE_UNIX_EPOCH_JULIAN_MS 210866760000000LL

/* 錠のバイト（上の説明）。 */
#define NOCTURNE_PENDING   ((uint64_t)PENDING_BYTE)
#define NOCTURNE_RESERVED  ((uint64_t)RESERVED_BYTE)
#define NOCTURNE_SHARED    ((uint64_t)SHARED_FIRST)
#define NOCTURNE_SHM_LOCKS (NOCTURNE_SHARED + SHARED_SIZE)
#define NOCTURNE_SHM_DMS   (NOCTURNE_SHM_LOCKS + SQLITE_SHM_NLOCK)

/* xShmMap で写した共有のメモリーの region */
struct nocturne_shm {
  int size;       /* region のバイト数 */
  int count;      /* map の長さ */
  void **map;     /* region の番号ごとの番地（まだ写していなければ NULL） */
};

struct nocturne_file {
  sqlite3_file base;
  n_document handle;
  enum n_document_access access; /* read か edit */
  int lock;       /* SQLite の錠の段（SQLITE_LOCK_*）。PENDING は EXCLUSIVE を待っている間 */
  int reserved;   /* RESERVED_BYTE の錠を持つ（SHARED から EXCLUSIVE へ直に進むこともある） */
  uint64_t id;    /* READ：開いた文書の項目の番号 */
  char *path;     /* READ：開き直すための完全なパス（sqlite3_malloc） */
  struct nocturne_shm *shm; /* xShmMap が始めたもの（sqlite3_malloc）、無ければ NULL */
};

/* xGetLastError が言う、この thread の最後の失敗 */
static _Thread_local n_result nocturne_error;

/* r（負の n_result）を覚え、SQLite の結果 code を返す */
static int nocturne_failed(n_result r, int code){
  nocturne_error = r;
  return code;
}

/* ---- 文書 ---- */

static n_result nocturne_close_handle(n_document document){
  return n_handle_close((n_handle){document.handle});
}

static n_result nocturne_open_document(const char *path, enum n_document_access access, n_document *result){
  return n_document_open(path, strlen(path), access, result);
}

/* 範囲の錠。待たない（wait が真なら取れるまで止まる）。 */
static n_result nocturne_claim(n_document document, uint64_t offset, uint64_t length, enum n_document_claim_kind how,
                               int wait){
  return n_document_claim(document, offset, length, how, (uint8_t)(wait!=0));
}

static int nocturne_shm_unmap(sqlite3_file *file, int delete_flag);

static int nocturne_close(sqlite3_file *file){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r;

  nocturne_shm_unmap(file, 0);
  r = nocturne_close_handle(f->handle);

  sqlite3_free(f->path);
  f->path = 0;
  f->handle.handle = -1;
  return r<0 ? nocturne_failed(r, SQLITE_IOERR_CLOSE) : SQLITE_OK;
}

static int nocturne_read(sqlite3_file *file, void *buf, int amount, sqlite3_int64 offset){
  struct nocturne_file *f = (struct nocturne_file *)file;
  size_t done = 0, want = (size_t)amount;

  while( done<want ){
    n_result r = n_document_read_at(f->handle, (uint64_t)offset + done, (uint8_t *)buf + done, want - done);

    if( r<0 ) return nocturne_failed(r, SQLITE_IOERR_READ);
    if( r==0 ){
      /* 文書の終わりの先：SQLite は足りない分を 0 で受け取る */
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

  while( done<want ){
    n_result r = n_document_write_at(f->handle, (uint64_t)offset + done, (const uint8_t *)buf + done, want - done);

    if( r==-N_ERR_NO_SPACE ) return nocturne_failed(r, SQLITE_FULL);
    if( r<=0 ) return nocturne_failed(r<0 ? r : -N_ERR_IO, SQLITE_IOERR_WRITE);
    done += (size_t)r;
  }
  return SQLITE_OK;
}

static int nocturne_truncate(sqlite3_file *file, sqlite3_int64 size){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r = n_document_set_size(f->handle, (uint64_t)size);

  return r<0 ? nocturne_failed(r, SQLITE_IOERR_TRUNCATE) : SQLITE_OK;
}

/* 媒体に届くまで待つ。READ のハンドルの保存は何もしない。 */
static int nocturne_sync(sqlite3_file *file, int flags){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r = n_document_commit(f->handle, N_DOCUMENT_COMMIT_KIND_WAIT);

  (void)flags;
  return r<0 ? nocturne_failed(r, SQLITE_IOERR_FSYNC) : SQLITE_OK;
}

static int nocturne_file_size(sqlite3_file *file, sqlite3_int64 *size){
  struct nocturne_file *f = (struct nocturne_file *)file;
  uint64_t bytes = 0;
  n_result r = n_document_size(f->handle, &bytes);

  if( r<0 ) return nocturne_failed(r, SQLITE_IOERR_FSTAT);
  *size = (sqlite3_int64)bytes;
  return SQLITE_OK;
}

/* 読むだけの接続が読みの取引を始める。SHARED の錠を持つ今は書き手がいないので、今の保存された版を
   開き直し、錠をそのハンドルへ移す。名前が別の文書を指すようになっていれば（消された、置き換えられた）、
   開いた文書の版を読み続ける。 */
static n_result nocturne_reread(struct nocturne_file *f){
  struct n_entry entry = {.bytes = sizeof entry};
  n_document h;
  n_result r = nocturne_open_document(f->path, N_DOCUMENT_ACCESS_READ, &h);

  if( r==-N_ERR_NOT_FOUND ) return 0;
  if( r<0 ) return r;
  r = n_document_info(h, &entry);
  if( r>=0 && entry.id==f->id ) r = nocturne_claim(h, NOCTURNE_SHARED, SHARED_SIZE, N_DOCUMENT_CLAIM_KIND_SHARED, false);
  if( r<0 || entry.id!=f->id ){
    nocturne_close_handle(h);
    return r<0 ? r : 0;
  }
  nocturne_close_handle(f->handle);
  f->handle = h;
  return 0;
}

/* 錠の結果：取れなければ SQLITE_BUSY、ほかの失敗は code。 */
static int nocturne_claimed(n_result r, int code){
  if( r==-N_ERR_NOT_READY ) return SQLITE_BUSY;
  return r<0 ? nocturne_failed(r, code) : SQLITE_OK;
}

/* SQLite が求めるのは SHARED、RESERVED、EXCLUSIVE（PENDING は EXCLUSIVE を待つ間の段）。待たない：SQLite の
   busy handler が待つ。 */
static int nocturne_lock(sqlite3_file *file, int level){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r;
  int rc;

  if( f->lock>=level ) return SQLITE_OK;
  if( level==SQLITE_LOCK_SHARED ){
    /* 書き手が PENDING を持つ間は入らない */
    r = nocturne_claim(f->handle, NOCTURNE_PENDING, 1, N_DOCUMENT_CLAIM_KIND_SHARED, false);
    if( r>=0 ){
      r = nocturne_claim(f->handle, NOCTURNE_SHARED, SHARED_SIZE, N_DOCUMENT_CLAIM_KIND_SHARED, false);
      n_document_release(f->handle, NOCTURNE_PENDING, 1);
    }
    if( r>=0 && f->access==N_DOCUMENT_ACCESS_READ && (r = nocturne_reread(f))<0 ){
      n_document_release(f->handle, NOCTURNE_SHARED, SHARED_SIZE);
    }
    if( (rc = nocturne_claimed(r, SQLITE_IOERR_RDLOCK))!=SQLITE_OK ) return rc;
    f->lock = SQLITE_LOCK_SHARED;
    return SQLITE_OK;
  }
  if( level==SQLITE_LOCK_RESERVED ){
    r = nocturne_claim(f->handle, NOCTURNE_RESERVED, 1, N_DOCUMENT_CLAIM_KIND_EXCLUSIVE, false);
    if( (rc = nocturne_claimed(r, SQLITE_IOERR_LOCK))!=SQLITE_OK ) return rc;
    f->reserved = 1;
    f->lock = SQLITE_LOCK_RESERVED;
    return SQLITE_OK;
  }
  if( f->lock<SQLITE_LOCK_PENDING ){
    r = nocturne_claim(f->handle, NOCTURNE_PENDING, 1, N_DOCUMENT_CLAIM_KIND_EXCLUSIVE, false);
    if( (rc = nocturne_claimed(r, SQLITE_IOERR_LOCK))!=SQLITE_OK ) return rc;
    f->lock = SQLITE_LOCK_PENDING;
  }
  /* 自分の SHARED の範囲の共有の錠を排他へ：ほかの読み手が去るまでは取れない */
  r = nocturne_claim(f->handle, NOCTURNE_SHARED, SHARED_SIZE, N_DOCUMENT_CLAIM_KIND_EXCLUSIVE, false);
  if( (rc = nocturne_claimed(r, SQLITE_IOERR_LOCK))!=SQLITE_OK ) return rc;
  f->lock = SQLITE_LOCK_EXCLUSIVE;
  return SQLITE_OK;
}

/* level は SHARED か NONE。 */
static int nocturne_unlock(sqlite3_file *file, int level){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r = 0;

  if( f->lock<=level ) return SQLITE_OK;
  if( f->lock==SQLITE_LOCK_EXCLUSIVE && level==SQLITE_LOCK_SHARED ){
    r = nocturne_claim(f->handle, NOCTURNE_SHARED, SHARED_SIZE, N_DOCUMENT_CLAIM_KIND_SHARED, false); /* 共有へはすぐ */
  }
  if( r>=0 && f->lock>=SQLITE_LOCK_PENDING ) r = n_document_release(f->handle, NOCTURNE_PENDING, 1);
  if( r>=0 && f->reserved ){
    r = n_document_release(f->handle, NOCTURNE_RESERVED, 1);
    f->reserved = 0;
  }
  if( r>=0 && level==SQLITE_LOCK_NONE ) r = n_document_release(f->handle, NOCTURNE_SHARED, SHARED_SIZE);
  if( r<0 ) return nocturne_failed(r, SQLITE_IOERR_UNLOCK);
  f->lock = level;
  return SQLITE_OK;
}

/* どれかの接続（これも）が RESERVED 以上を持つか：RESERVED_BYTE の共有の錠を試しに取って見る。 */
static int nocturne_check_reserved_lock(sqlite3_file *file, int *reserved){
  struct nocturne_file *f = (struct nocturne_file *)file;
  n_result r;

  if( f->reserved || f->lock>=SQLITE_LOCK_PENDING ){
    *reserved = 1;
    return SQLITE_OK;
  }
  r = nocturne_claim(f->handle, NOCTURNE_RESERVED, 1, N_DOCUMENT_CLAIM_KIND_SHARED, false);
  if( r==-N_ERR_NOT_READY ){
    *reserved = 1;
    return SQLITE_OK;
  }
  if( r<0 || (r = n_document_release(f->handle, NOCTURNE_RESERVED, 1))<0 ){
    return nocturne_failed(r, SQLITE_IOERR_CHECKRESERVEDLOCK);
  }
  *reserved = 0;
  return SQLITE_OK;
}

/* ---- WAL の共有のメモリー ---- */

/* 初めて写す前に DMS の錠を取る。排他で取れれば、共有のメモリーを使う接続はほかにいない：前の接続たちが
   残した region の中身は WAL と合わないことがあるので 0 にする。 */
static n_result nocturne_shm_start(struct nocturne_file *f, int size){
  n_result r = nocturne_claim(f->handle, NOCTURNE_SHM_DMS, 1, N_DOCUMENT_CLAIM_KIND_EXCLUSIVE, false);

  if( r==-N_ERR_NOT_READY ){
    return nocturne_claim(f->handle, NOCTURNE_SHM_DMS, 1, N_DOCUMENT_CLAIM_KIND_SHARED, true);
  }
  if( r<0 ) return r;
  for( uint32_t region = 0; r>=0; region++ ){
    n_shared h;
    n_result got = n_document_memory(f->handle, region, (size_t)size, false, &h);

    if( got==-N_ERR_NOT_FOUND ) break;
    if( got<0 ){
      r = got;
      break;
    }
    r = n_shared_map(h, (size_t)size, N_MEMORY_ACCESS_READ_WRITE);
    n_handle_close((n_handle){h.handle});
    if( r>=0 ){
      memset((void *)(uintptr_t)r, 0, (size_t)size);
      n_memory_release((size_t)r, (size_t)size);
    }
  }
  if( r>=0 ) r = nocturne_claim(f->handle, NOCTURNE_SHM_DMS, 1, N_DOCUMENT_CLAIM_KIND_SHARED, false);
  if( r<0 ) n_document_release(f->handle, NOCTURNE_SHM_DMS, 1);
  return r;
}

static int nocturne_shm_map(sqlite3_file *file, int region, int size, int extend, void volatile **out){
  struct nocturne_file *f = (struct nocturne_file *)file;
  struct nocturne_shm *shm = f->shm;
  n_shared h;
  n_result r;
  void *at;

  *out = 0;
  if( f->access==N_DOCUMENT_ACCESS_READ ) return SQLITE_READONLY_CANTINIT;
  if( !shm ){
    if( !(shm = sqlite3MallocZero(sizeof *shm)) ) return SQLITE_IOERR_NOMEM;
    if( (r = nocturne_shm_start(f, size))<0 ){
      sqlite3_free(shm);
      return nocturne_failed(r, SQLITE_IOERR_SHMOPEN);
    }
    shm->size = size;
    f->shm = shm;
  }
  if( size!=shm->size ) return SQLITE_IOERR_SHMSIZE;
  if( region<shm->count && shm->map[region] ){
    *out = shm->map[region];
    return SQLITE_OK;
  }
  r = n_document_memory(f->handle, (uint32_t)region, (size_t)size, extend!=0, &h);
  if( r==-N_ERR_NOT_FOUND ) return SQLITE_OK; /* まだ無く、作らない */
  if( r<0 ) return nocturne_failed(r, SQLITE_IOERR_SHMMAP);
  if( region>=shm->count ){
    void **grown = sqlite3_realloc64(shm->map, sizeof *grown * (sqlite3_uint64)(region + 1));

    if( !grown ){
      n_handle_close((n_handle){h.handle});
      return SQLITE_IOERR_NOMEM;
    }
    memset(grown + shm->count, 0, sizeof *grown * (size_t)(region + 1 - shm->count));
    shm->map = grown;
    shm->count = region + 1;
  }
  r = n_shared_map(h, (size_t)size, N_MEMORY_ACCESS_READ_WRITE);
  n_handle_close((n_handle){h.handle}); /* マップは頁を持ち続ける */
  if( r<0 ) return nocturne_failed(r, SQLITE_IOERR_SHMMAP);
  at = (void *)(uintptr_t)r;
  shm->map[region] = at;
  *out = at;
  return SQLITE_OK;
}

/* 錠の n 個の枠 offset から。待たない。持っていない枠を放すのは何もしない。 */
static int nocturne_shm_lock(sqlite3_file *file, int offset, int n, int flags){
  struct nocturne_file *f = (struct nocturne_file *)file;
  uint64_t at = NOCTURNE_SHM_LOCKS + (uint64_t)offset;
  n_result r;

  if( flags & SQLITE_SHM_UNLOCK ){
    r = n_document_release(f->handle, at, (uint64_t)n);
    return r<0 && r!=-N_ERR_INVALID ? nocturne_failed(r, SQLITE_IOERR_SHMLOCK) : SQLITE_OK;
  }
  r = nocturne_claim(f->handle, at, (uint64_t)n, (flags & SQLITE_SHM_SHARED) ? N_DOCUMENT_CLAIM_KIND_SHARED : N_DOCUMENT_CLAIM_KIND_EXCLUSIVE, false);
  return nocturne_claimed(r, SQLITE_IOERR_SHMLOCK);
}

static void nocturne_shm_barrier(sqlite3_file *file){
  (void)file;
  __atomic_thread_fence(__ATOMIC_SEQ_CST);
}

/* 写像を外し、DMS の錠を放す。region は文書が持ち、最後のハンドルが閉じると消えるので、delete_flag で
   消すものは無い。 */
static int nocturne_shm_unmap(sqlite3_file *file, int delete_flag){
  struct nocturne_file *f = (struct nocturne_file *)file;
  struct nocturne_shm *shm = f->shm;

  (void)delete_flag;
  if( !shm ) return SQLITE_OK;
  for( int i = 0; i<shm->count; i++ ){
    if( shm->map[i] ) n_memory_release((size_t)(uintptr_t)shm->map[i], (size_t)shm->size);
  }
  n_document_release(f->handle, NOCTURNE_SHM_DMS, 1);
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

/* ストアは書込み時複写：書いたバイトの隣は、電源が切れても変わらない */
static int nocturne_device_characteristics(sqlite3_file *file){
  (void)file;
  return SQLITE_IOCAP_POWERSAFE_OVERWRITE;
}

/* 版 2：xShm* がある。xFetch（写像）は無い。xSectorSize が無ければ SQLITE_DEFAULT_SECTOR_SIZE。 */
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

/* 書ける文書として開く：CREATE と EXCLUSIVE は新しい文書、CREATE は無ければ作る */
static n_result nocturne_open_edit(const char *path, int flags, n_document *h){
  n_result r;

  if( (flags & SQLITE_OPEN_CREATE) && (flags & SQLITE_OPEN_EXCLUSIVE) ){
    return nocturne_open_document(path, N_DOCUMENT_ACCESS_CREATE, h);
  }
  r = nocturne_open_document(path, N_DOCUMENT_ACCESS_EDIT, h);
  if( r==-N_ERR_NOT_FOUND && (flags & SQLITE_OPEN_CREATE) ){
    r = nocturne_open_document(path, N_DOCUMENT_ACCESS_CREATE, h);
    if( r==-N_ERR_EXISTS ) r = nocturne_open_document(path, N_DOCUMENT_ACCESS_EDIT, h); /* ほかが作った */
  }
  return r;
}

/* 一時の文書の名前：利用者の一時フォルダーの中の新しい名前（sqlite3_malloc、NULL はメモリー切れか乱数の失敗） */
static char *nocturne_temp_path(void){
  uint64_t number;
  char folder[NOCTURNE_PATH_MAX];
  n_result n;

  if( n_random((uint8_t *)&number, sizeof number)<0 ) return 0;
  n = n_temp_folder(folder, sizeof folder);
  if( n<0 || (size_t)n>=sizeof folder ) return 0;
  return sqlite3_mprintf("%.*s\\sqlite-%016llx", (int)n, folder, (unsigned long long)number);
}

/* 読むだけの接続の文書：開き直すためにパスと項目の番号を持つ */
static n_result nocturne_keep_path(struct nocturne_file *f, const char *path){
  struct n_entry entry = {.bytes = sizeof entry};
  n_result r = n_document_info(f->handle, &entry);

  if( r<0 ) return r;
  f->id = entry.id;
  f->path = sqlite3_mprintf("%s", path);
  return f->path ? 0 : -N_ERR_NO_MEMORY;
}

static int nocturne_open(sqlite3_vfs *vfs, sqlite3_filename name, sqlite3_file *file, int flags, int *out_flags){
  struct nocturne_file *f = (struct nocturne_file *)file;
  char *temp = 0;
  const char *path = name;
  n_document h;
  n_result r = 0;

  (void)vfs;
  memset(f, 0, sizeof *f);
  if( !path ){
    if( !(temp = nocturne_temp_path()) ) return SQLITE_IOERR_NOMEM;
    path = temp;
    flags |= SQLITE_OPEN_CREATE | SQLITE_OPEN_EXCLUSIVE | SQLITE_OPEN_DELETEONCLOSE;
  }
  f->access = (flags & SQLITE_OPEN_READONLY) ? N_DOCUMENT_ACCESS_READ : N_DOCUMENT_ACCESS_EDIT;
  r = f->access==N_DOCUMENT_ACCESS_READ ? nocturne_open_document(path, N_DOCUMENT_ACCESS_READ, &h)
                                         : nocturne_open_edit(path, flags, &h);
  if( (r==-N_ERR_DENIED || r==-N_ERR_READ_ONLY) && f->access==N_DOCUMENT_ACCESS_EDIT ){
    /* SQLITE_OPEN_READWRITE は、書けなければ読むだけで開く */
    f->access = N_DOCUMENT_ACCESS_READ;
    r = nocturne_open_document(path, N_DOCUMENT_ACCESS_READ, &h);
  }
  if( r<0 ){
    sqlite3_free(temp);
    return nocturne_failed(r, SQLITE_CANTOPEN);
  }
  f->handle = h;
  r = 0;
  if( flags & SQLITE_OPEN_DELETEONCLOSE ) r = n_entry_remove(path, strlen(path));
  if( r>=0 && f->access==N_DOCUMENT_ACCESS_READ ) r = nocturne_keep_path(f, path);
  sqlite3_free(temp);
  if( r<0 ){
    nocturne_close_handle(h);
    sqlite3_free(f->path);
    return nocturne_failed(r, SQLITE_CANTOPEN);
  }
  f->base.pMethods = &nocturne_io;
  if( out_flags ){
    *out_flags = f->access==N_DOCUMENT_ACCESS_READ
      ? (flags & ~(SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE)) | SQLITE_OPEN_READONLY
      : flags;
  }
  return SQLITE_OK;
}

/* 名前を消す。sync_dir は消えが媒体に届くまで待つ：開いた文書の保存は、その文書の記録（名前の消えも）を待つ。 */
static int nocturne_delete(sqlite3_vfs *vfs, const char *path, int sync_dir){
  n_document h = {.handle = -1};
  n_result r = 0;

  (void)vfs;
  if( sync_dir ) r = nocturne_open_document(path, N_DOCUMENT_ACCESS_EDIT, &h);
  if( r>=0 ){
    r = n_entry_remove(path, strlen(path));
    if( r>=0 && h.handle>=0 ) r = n_document_commit(h, N_DOCUMENT_COMMIT_KIND_WAIT);
  }
  if( h.handle>=0 ) nocturne_close_handle(h);
  if( r==-N_ERR_NOT_FOUND ) return SQLITE_IOERR_DELETE_NOENT;
  return r<0 ? nocturne_failed(r, SQLITE_IOERR_DELETE) : SQLITE_OK;
}

/* SQLITE_ACCESS_EXISTS は空でない文書かフォルダー。SQLITE_ACCESS_READWRITE は、文書なら書けるハンドルが
   開くか。フォルダーに書けるかを先に知る口は無く、書けなければ作るときに denied が返る。 */
static int nocturne_access(sqlite3_vfs *vfs, const char *path, int flags, int *out){
  struct n_entry entry = {.bytes = sizeof entry};
  n_result r = n_entry_info(path, strlen(path), &entry);
  n_document h;

  (void)vfs;
  *out = 0;
  if( r==-N_ERR_NOT_FOUND || r==-N_ERR_DENIED ) return SQLITE_OK;
  if( r<0 ) return nocturne_failed(r, SQLITE_IOERR_ACCESS);
  if( flags==SQLITE_ACCESS_EXISTS ){
    *out = entry.kind==N_KIND_FOLDER || entry.size>0;
  }else if( flags==SQLITE_ACCESS_READWRITE && entry.kind==N_KIND_DOCUMENT ){
    *out = nocturne_open_document(path, N_DOCUMENT_ACCESS_EDIT, &h)>=0;
    if( *out ) nocturne_close_handle(h);
  }else{
    *out = 1;
  }
  return SQLITE_OK;
}

/* 完全なパス（NUL で終える。size に入らなければ SQLITE_CANTOPEN）。 */
static int nocturne_full_pathname(sqlite3_vfs *vfs, const char *name, int size, char *out){
  n_result r = n_path_complete(name, strlen(name), out, (size_t)size);

  (void)vfs;
  if( r>=0 && r>=size ) r = -N_ERR_NAME_TOO_LONG;
  if( r<0 ) return nocturne_failed(r, SQLITE_CANTOPEN);
  out[r] = 0;
  return SQLITE_OK;
}

static int nocturne_randomness(sqlite3_vfs *vfs, int size, char *out){
  (void)vfs;
  return n_random((uint8_t *)out, (size_t)size)<0 ? 0 : size;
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
  char text[128];
  n_result n = n_result_text(nocturne_error, text, sizeof text);

  (void)vfs;
  if( n<0 ) n = 0;
  if( size>0 ) sqlite3_snprintf(size, out, "%.*s", (int)(n<(n_result)sizeof text ? n : (n_result)sizeof text), text);
  return (int)-nocturne_error;
}

/* 版 2。xDl*（拡張の読み込み）は無く、xCurrentTime は核が呼ばない（xCurrentTimeInt64 だけ）。 */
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

/* SQLITE_MUTEX_STATIC_MAIN から SQLITE_MUTEX_STATIC_VFS3 まで。静的な mutex は再帰しない：0 で埋めた
   mtx_t は開いた普通の mutex なので、初めの手順は要らない。 */
static sqlite3_mutex nocturne_static_mutexes[SQLITE_MUTEX_STATIC_VFS3 - SQLITE_MUTEX_STATIC_MAIN + 1];

static int nocturne_mutex_init(void){
  return SQLITE_OK;
}

static int nocturne_mutex_end(void){
  return SQLITE_OK;
}

static sqlite3_mutex *nocturne_mutex_alloc(int type){
  sqlite3_mutex *p;

  if( type==SQLITE_MUTEX_FAST || type==SQLITE_MUTEX_RECURSIVE ){
    p = sqlite3MallocZero(sizeof *p);
    if( p ) mtx_init(&p->mtx, type==SQLITE_MUTEX_RECURSIVE ? mtx_plain | mtx_recursive : mtx_plain);
    return p;
  }
#ifdef SQLITE_ENABLE_API_ARMOR
  if( type<SQLITE_MUTEX_STATIC_MAIN || type>SQLITE_MUTEX_STATIC_VFS3 ){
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
  return mtx_trylock(&p->mtx)==thrd_success ? SQLITE_OK : SQLITE_BUSY;
}

static void nocturne_mutex_leave(sqlite3_mutex *p){
  mtx_unlock(&p->mtx);
}

SQLITE_PRIVATE sqlite3_mutex_methods const *sqlite3DefaultMutex(void){
  /* xMutexHeld と xMutexNotheld は SQLITE_DEBUG の assert だけが使う */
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
  __atomic_thread_fence(__ATOMIC_SEQ_CST);
}
