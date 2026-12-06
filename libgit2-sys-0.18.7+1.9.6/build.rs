use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// libgit2 を組む先。土台の層（src/util の win32・unix・nocturne）と、OS が持つ部品が違う。
#[derive(Clone, Copy, PartialEq)]
enum Platform {
    Windows,
    Apple,
    Nocturne,
    Unix,
}

/// 系の libgit2 を使えるなら、その場所を伝える。
fn try_system_libgit2() -> Result<pkg_config::Library, Box<dyn std::error::Error>> {
    match pkg_config::Config::new()
        .range_version("2.0.0".."2.1.0")
        .probe("libgit2")
    {
        Ok(lib) => {
            for include in &lib.include_paths {
                println!("cargo:root={}", include.display());
            }
            Ok(lib)
        }
        Err(e) => {
            println!("cargo:warning=failed to probe system libgit2: {e}");
            Err(e.into())
        }
    }
}

fn main() {
    println!("cargo:rustc-check-cfg=cfg(libgit2_vendored)");

    let https = env::var("CARGO_FEATURE_HTTPS").is_ok();
    let ssh = env::var("CARGO_FEATURE_SSH").is_ok();
    let vendored = env::var("CARGO_FEATURE_VENDORED").is_ok();
    let zlib_ng_compat = env::var("CARGO_FEATURE_ZLIB_NG_COMPAT").is_ok();

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let platform = if target_os == "nocturne" {
        Platform::Nocturne
    } else if env::var("CARGO_CFG_TARGET_FAMILY").map_or(false, |f| f.split(',').any(|f| f == "windows")) {
        Platform::Windows
    } else if env::var("CARGO_CFG_TARGET_VENDOR").map_or(false, |v| v == "apple") {
        Platform::Apple
    } else {
        Platform::Unix
    };
    if ssh && platform == Platform::Nocturne {
        panic!("Nocturne には SSH の client が無い：libgit2-sys の feature `ssh` は Nocturne では組めない");
    }

    // Specify `LIBGIT2_NO_VENDOR` to force to use system libgit2.
    // Due to the additive nature of Cargo features, if some crate in the
    // dependency graph activates `vendored` feature, there is no way to revert
    // it back. This env var serves as a workaround for this purpose.
    println!("cargo:rerun-if-env-changed=LIBGIT2_NO_VENDOR");
    let forced_no_vendor = env::var_os("LIBGIT2_NO_VENDOR").map_or(false, |s| s != "0");

    // Nocturne には入れておく共有の library も pkg-config も無い：プログラムは自分の library を持つ。
    if forced_no_vendor && platform == Platform::Nocturne {
        panic!("`LIBGIT2_NO_VENDOR` は Nocturne では使えない：系の libgit2 は無く、libgit2 はプログラムと一緒に組む");
    }
    if forced_no_vendor {
        if try_system_libgit2().is_err() {
            panic!(
                "\
The environment variable `LIBGIT2_NO_VENDOR` has been set but no compatible system libgit2 could be found.
The build is now aborting. To disable, unset the variable or use `LIBGIT2_NO_VENDOR=0`.
",
            );
        }

        // We've reached here, implying we're using system libgit2.
        return;
    }

    // To use zlib-ng in zlib-compat mode, we have to build libgit2 ourselves.
    let try_to_use_system_libgit2 = !vendored && !zlib_ng_compat && platform != Platform::Nocturne;
    if try_to_use_system_libgit2 && try_system_libgit2().is_ok() {
        // using system libgit2 has worked
        return;
    }

    println!("cargo:rustc-cfg=libgit2_vendored");

    if !Path::new("libgit2/src").exists() {
        let _ = Command::new("git")
            .args(&["submodule", "update", "--init", "libgit2"])
            .status();
    }

    let dst = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let include = dst.join("include");
    let mut cfg = cc::Build::new();
    fs::create_dir_all(&include).unwrap();

    // Copy over all header files
    cp_r("libgit2/include", &include);

    // 古い名（deprecated.h など）は持たない：lib.rs は 2.0 の今の口だけを結ぶ。静的な library なので、公の
    // 関数の宣言に dllimport も visibility も付けない（GIT_STATIC）。
    cfg.include(&include)
        .include("libgit2/src/libgit2")
        .include("libgit2/src/util")
        .out_dir(dst.join("build"))
        .warnings(false)
        .define("GIT_DEPRECATE_HARD", None)
        .define("GIT_STATIC", None);

    // Include all cross-platform C files
    add_c_files(&mut cfg, "libgit2/src/libgit2");
    add_c_files(&mut cfg, "libgit2/src/util");

    // These are activated by features, but they're all unconditionally always
    // compiled apparently and have internal #define's to make sure they're
    // compiled correctly.
    add_c_files(&mut cfg, "libgit2/src/libgit2/transports");
    add_c_files(&mut cfg, "libgit2/src/libgit2/streams");

    // external/system xdiff is not yet supported
    cfg.include("libgit2/deps/xdiff");
    add_c_files(&mut cfg, "libgit2/deps/xdiff");

    // The reftable reference backend.
    cfg.include("libgit2/deps/reftable");
    add_c_files(&mut cfg, "libgit2/deps/reftable");

    // Use the included PCRE2 regex backend.
    // Keep these settings aligned with libgit2's bundled PCRE2 configuration.
    cfg.include("libgit2/deps/pcre2")
        .define("PCRE2_STATIC", None)
        .define("PCRE2_EXPORT", Some(""))
        .define("PCRE2_EXP_DECL", Some(""))
        .define("PCRE2_EXP_DEFN", Some(""))
        .define("PCRE2_CODE_UNIT_WIDTH", Some("8"))
        .define("SUPPORT_PCRE2_8", Some("1"))
        .define("SUPPORT_UNICODE", Some("1"))
        .define("LINK_SIZE", Some("2"))
        .define("HEAP_LIMIT", Some("20000000"))
        .define("MATCH_LIMIT", Some("10000000"))
        .define("MATCH_LIMIT_DEPTH", Some("MATCH_LIMIT"))
        .define("MAX_VARLOOKBEHIND", Some("255"))
        .define("NEWLINE_DEFAULT", Some("2"))
        .define("PARENS_NEST_LIMIT", Some("250"))
        .define("MAX_NAME_SIZE", Some("128"))
        .define("MAX_NAME_COUNT", Some("10000"));
    add_pcre2_files(&mut cfg);

    cfg.file("libgit2/src/util/allocators/failalloc.c");
    cfg.file("libgit2/src/util/allocators/stdalloc.c");

    let mut features = vec![
        "GIT_THREADS",
        "GIT_SHA1_BUILTIN",
        "GIT_COMPRESSION_ZLIB",
        "GIT_REGEX_BUILTIN",
        "GIT_HTTP",
    ];
    if env::var("CARGO_CFG_TARGET_POINTER_WIDTH").unwrap() == "32" {
        features.push("GIT_ARCH_32");
    } else {
        features.push("GIT_ARCH_64");
    }

    match platform {
        Platform::Windows => {
            if target_env == "msvc" {
                cfg.define("_CRT_SECURE_NO_DEPRECATE", None);
                cfg.define("_CRT_SECURE_NO_WARNINGS", None);
            }
            add_c_files(&mut cfg, "libgit2/src/util/win32");
            cfg.define("STRSAFE_NO_DEPRECATE", None);
            cfg.define("WIN32", None);
            cfg.define("_WIN32_WINNT", Some("0x0600"));

            // libgit2's build system claims that forks like mingw-w64 of MinGW
            // still want this define to use C99 stdio functions automatically.
            // Apparently libgit2 breaks at runtime if this isn't here? Who knows!
            if target_env == "gnu" {
                cfg.define("__USE_MINGW_ANSI_STDIO", "1");
            }
            features.extend(["GIT_THREADS_WIN32", "GIT_NSEC", "GIT_NSEC_WIN32", "GIT_IO_WSAPOLL", "GIT_QSORT_MSC"]);
        }
        Platform::Apple => {
            add_c_files(&mut cfg, "libgit2/src/util/unix");
            cfg.flag("-fvisibility=hidden");
            features.extend([
                "GIT_THREADS_PTHREADS",
                "GIT_NSEC",
                "GIT_NSEC_MTIMESPEC",
                "GIT_IO_POLL",
                "GIT_IO_SELECT",
                "GIT_QSORT_BSD",
                "GIT_I18N",
                "GIT_I18N_ICONV",
            ]);
        }
        Platform::Nocturne => {
            // 土台の層は n_* と http.NLIB を直に呼ぶ。
            add_c_files(&mut cfg, "libgit2/src/util/nocturne");
            if let Some(os_dir) = env::var_os("NOCTURNE_OS_DIR") {
                let os_dir = PathBuf::from(os_dir);
                cfg.include(os_dir.join("user/lib/http/include"));
                cfg.include(os_dir.join("user/lib/url/include"));
                cfg.include(os_dir.join("user/lib/net/include"));
            }
            features.extend(["GIT_THREADS_NOCTURNE", "GIT_NSEC", "GIT_NSEC_MTIM"]);
        }
        Platform::Unix => {
            add_c_files(&mut cfg, "libgit2/src/util/unix");
            cfg.flag("-fvisibility=hidden");
            features.extend(["GIT_THREADS_PTHREADS", "GIT_IO_POLL", "GIT_IO_SELECT"]);
            if target_os != "android" {
                features.extend(["GIT_NSEC", "GIT_NSEC_MTIM"]);
            }
            if target_os == "linux" && target_env == "gnu" {
                // glibc は GNU の形の qsort_r を _GNU_SOURCE の下で宣言する（libgit2 の cmake/DefaultCFlags.cmake と同じ定義）。
                cfg.define("_GNU_SOURCE", None);
                features.push("GIT_QSORT_GNU");
            }
            if target_os == "solaris" || target_os == "illumos" {
                cfg.define("_POSIX_C_SOURCE", "200112L");
                cfg.define("__EXTENSIONS__", None);
            }
        }
    }

    // HTTP の client。Nocturne では OS の HTTP の client（C ライブラリーの http.h）が TLS まで運ぶので、
    // feature `https` を問わず transports/nocturne_http.c を使い、libgit2 の client と解析器は組まない。
    if platform == Platform::Nocturne {
        features.extend(["GIT_HTTPS", "GIT_HTTPS_NOCTURNE"]);
    } else {
        cfg.include("libgit2/deps/llhttp");
        add_c_files(&mut cfg, "libgit2/deps/llhttp");
        features.push("GIT_HTTPPARSER_BUILTIN");
        if https {
            features.push("GIT_HTTPS");
            match platform {
                Platform::Windows => features.push("GIT_HTTPS_WINHTTP"),
                Platform::Apple => features.push("GIT_HTTPS_SECURETRANSPORT"),
                _ => {
                    features.push("GIT_HTTPS_OPENSSL");
                    if let Some(path) = env::var_os("DEP_OPENSSL_INCLUDE") {
                        cfg.include(path);
                    }
                }
            }
        }
    }

    if ssh {
        if let Some(path) = env::var_os("DEP_SSH2_INCLUDE") {
            cfg.include(path);
        }
        features.extend(["GIT_SSH", "GIT_SSH_LIBSSH2", "GIT_SSH_LIBSSH2_MEMORY_CREDENTIALS"]);
    }

    // Use the CollisionDetection SHA1 implementation.
    cfg.define("SHA1DC_NO_STANDARD_INCLUDES", "1");
    cfg.define("SHA1DC_CUSTOM_INCLUDE_SHA1_C", "\"git2_util.h\"");
    cfg.define("SHA1DC_CUSTOM_INCLUDE_UBC_CHECK_C", "\"git2_util.h\"");
    cfg.define("SHA1DC_FORCE_ALIGNED_ACCESS", None);
    cfg.file("libgit2/src/util/hash/collisiondetect.c");
    cfg.file("libgit2/src/util/hash/sha1dc/sha1.c");
    cfg.file("libgit2/src/util/hash/sha1dc/ubc_check.c");

    match (platform, https) {
        (Platform::Windows, true) => {
            features.push("GIT_SHA256_WIN32");
            cfg.file("libgit2/src/util/hash/win32.c");
        }
        (Platform::Apple, true) => {
            features.push("GIT_SHA256_COMMON_CRYPTO");
            cfg.file("libgit2/src/util/hash/common_crypto.c");
        }
        (Platform::Unix, true) => {
            features.push("GIT_SHA256_OPENSSL");
            cfg.define("OPENSSL_API_COMPAT", "0x10100000L");
            cfg.file("libgit2/src/util/hash/openssl.c");
        }
        _ => {
            features.push("GIT_SHA256_BUILTIN");
            cfg.file("libgit2/src/util/hash/builtin.c");
            cfg.file("libgit2/src/util/hash/rfc6234/sha224-256.c");
        }
    }

    if let Some(path) = env::var_os("DEP_Z_INCLUDE") {
        cfg.include(path);
    }

    let mut header = String::from("#ifndef INCLUDE_features_h__\n#define INCLUDE_features_h__\n");
    for feature in &features {
        header.push_str(&format!("#define {feature} 1\n"));
    }
    header.push_str("#endif\n");
    fs::write(include.join("git2_features.h"), header).unwrap();

    cfg.compile("git2");

    println!("cargo:root={}", dst.display());

    if platform == Platform::Nocturne {
        println!("cargo:rustc-link-lib=dylib=http");
    }

    if platform == Platform::Windows {
        println!("cargo:rustc-link-lib=winhttp");
        println!("cargo:rustc-link-lib=rpcrt4");
        println!("cargo:rustc-link-lib=ole32");
        println!("cargo:rustc-link-lib=crypt32");
        println!("cargo:rustc-link-lib=secur32");
        println!("cargo:rustc-link-lib=advapi32");
    }

    if platform == Platform::Apple {
        println!("cargo:rustc-link-lib=iconv");
        println!("cargo:rustc-link-lib=framework=Security");
        println!("cargo:rustc-link-lib=framework=CoreFoundation");
    }

    println!("cargo:rerun-if-changed=libgit2/include");
    println!("cargo:rerun-if-changed=libgit2/src");
    println!("cargo:rerun-if-changed=libgit2/deps");
}

fn cp_r(from: impl AsRef<Path>, to: impl AsRef<Path>) {
    for e in from.as_ref().read_dir().unwrap() {
        let e = e.unwrap();
        let from = e.path();
        let to = to.as_ref().join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            fs::create_dir_all(&to).unwrap();
            cp_r(&from, &to);
        } else {
            println!("{} => {}", from.display(), to.display());
            fs::copy(&from, &to).unwrap();
        }
    }
}

fn add_c_files(build: &mut cc::Build, path: impl AsRef<Path>) {
    let path = path.as_ref();
    if !path.exists() {
        panic!("Path {} does not exist", path.display());
    }
    // sort the C files to ensure a deterministic build for reproducible builds
    let dir = path.read_dir().unwrap();
    let mut paths = dir.collect::<io::Result<Vec<_>>>().unwrap();
    paths.sort_by_key(|e| e.path());

    for e in paths {
        let path = e.path();
        if e.file_type().unwrap().is_dir() {
            // skip dirs for now
        } else if path.extension().and_then(|s| s.to_str()) == Some("c") {
            build.file(&path);
        }
    }
}

fn add_pcre2_files(build: &mut cc::Build) {
    // Keep this list in sync with libgit2's PCRE2_SOURCES:
    // https://github.com/libgit2/libgit2/blob/f7a4071c766ceea3915415e22134cbe3e581c420/deps/pcre2/CMakeLists.txt#L65-L96
    let root = Path::new("libgit2/deps/pcre2");
    for file in &[
        "pcre2_auto_possess.c",
        "pcre2_chartables.c",
        "pcre2_chkdint.c",
        "pcre2_compile.c",
        "pcre2_compile_cgroup.c",
        "pcre2_compile_class.c",
        "pcre2_config.c",
        "pcre2_context.c",
        "pcre2_convert.c",
        "pcre2_dfa_match.c",
        "pcre2_error.c",
        "pcre2_extuni.c",
        "pcre2_find_bracket.c",
        "pcre2_maketables.c",
        "pcre2_match.c",
        "pcre2_match_data.c",
        "pcre2_match_next.c",
        "pcre2_newline.c",
        "pcre2_ord2utf.c",
        "pcre2_pattern_info.c",
        "pcre2_script_run.c",
        "pcre2_serialize.c",
        "pcre2_string_utils.c",
        "pcre2_study.c",
        "pcre2_substitute.c",
        "pcre2_substring.c",
        "pcre2_tables.c",
        "pcre2_ucd.c",
        "pcre2_valid_utf.c",
        "pcre2_xclass.c",
    ] {
        build.file(root.join(file));
    }
}
