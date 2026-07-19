use std::env;
use std::ffi::{CStr, CString};
use std::fs::{self, File};
use std::io::Write;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::path::Path;
use std::process;
use std::ptr;
use std::sync::atomic::{AtomicU64, Ordering};

use aes::AES128;
use bincode::Options;
use checksum::{compute_crt_checksum, derive_mac_key, validate_blake3, validate_keyed_blake3};
use lz4_flex::decompress_into;
use whitebox::{decrypt_message, NTRUVector, WhiteData};

const BIGMONKE_BYTES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/BIGMONKE"));
const HASH_SIZE: usize = 32;
const HASHES_SIZE: usize = 4 * HASH_SIZE;
const SIZES_SIZE: usize = 5 * 8;
const FOOTER_SIZE: usize = 16;
const MAGIC: &[u8; 8] = b"RPACK001";
const FORMAT_VERSION: u16 = 2;
const FLAG_ANTI_ANALYSIS: u16 = 1;

static STAGE_COUNTER: AtomicU64 = AtomicU64::new(0);

static mut ORIGINAL_SIGPIPE: Option<libc::sigaction> = None;

extern "C" fn capture_sigpipe_disposition() {
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        if libc::sigaction(libc::SIGPIPE, std::ptr::null(), &mut action) == 0 {
            ORIGINAL_SIGPIPE = Some(action);
        }
    }
}

#[link_section = ".init_array"]
#[used]
static CAPTURE_SIGPIPE: extern "C" fn() = capture_sigpipe_disposition;

extern "C" {
    static mut environ: *mut *mut libc::c_char;
}

const WB_DEGREE: usize = 512;
const WB_MODULUS: i64 = 1_231_873;
const WB_K: usize = 5;
const MAX_DECOMPRESSED: u64 = 2 * 1024 * 1024 * 1024;

struct Footer {
    flags: u16,
}

struct Packet<'a> {
    encrypted: &'a [u8],
    a1: &'a [u8],
    a2: &'a [u8],
    white: &'a [u8],
    decompressed_size: u64,
    original_mac: [u8; 32],
    compressed_mac: [u8; 32],
    key_hash: [u8; 32],
    sizes: &'a [u8],
    sizes_mac: [u8; 32],
}

fn main() {
    let argv = match collect_arguments() {
        Ok(value) => value,
        Err(message) => die(&message),
    };
    let envp = match collect_environment() {
        Ok(value) => value,
        Err(message) => die(&message),
    };

    let data = match read_self() {
        Ok(data) => data,
        Err(message) => die(&message),
    };
    if !verify_self_hash(&data) {
        die("integrity check failed");
    }
    let footer = parse_footer(&data);
    let anti_analysis = footer.flags & FLAG_ANTI_ANALYSIS != 0;
    if anti_analysis {
        run_anti_analysis();
    }

    unsafe {
        libc::prctl(libc::PR_SET_DUMPABLE, 0, 0, 0, 0);
    }
    set_process_name(&argv);

    let packet = parse_packet(&data, anti_analysis);

    let white: WhiteData = decode(&packet.white, anti_analysis, "white-box data");
    let a1: NTRUVector = decode(&packet.a1, anti_analysis, "a1");
    let a2: NTRUVector = decode(&packet.a2, anti_analysis, "a2");
    validate_whitebox(&white, &a1, &a2, anti_analysis);

    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let recovered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        decrypt_message(&white, &a1, &a2, WB_DEGREE, WB_MODULUS)
    }));
    std::panic::set_hook(previous_hook);
    let recovered = match recovered {
        Ok(bits) => bits,
        Err(_) => fail("white-box decryption failed", anti_analysis),
    };
    let aes_key = bits_to_key(&recovered);

    if !validate_blake3(&aes_key, &packet.key_hash) {
        fail("recovered key does not match its checksum", anti_analysis);
    }

    let mac_key = derive_mac_key(&aes_key);
    if !validate_keyed_blake3(&mac_key, packet.sizes, &packet.sizes_mac) {
        fail("size authentication failed", anti_analysis);
    }
    let aes = AES128::new(&aes_key);
    let compressed_data = match aes.decrypt_cbc(packet.encrypted) {
        Some(data) => data,
        None => fail("payload decryption or padding failed", anti_analysis),
    };

    if !validate_keyed_blake3(&mac_key, &compressed_data, &packet.compressed_mac) {
        fail("compressed payload authentication failed", anti_analysis);
    }

    if packet.decompressed_size == 0 || packet.decompressed_size > MAX_DECOMPRESSED {
        fail("invalid decompressed size", anti_analysis);
    }
    let max_from_compressed = (compressed_data.len() as u64)
        .saturating_mul(255)
        .saturating_add(65_536);
    if packet.decompressed_size > max_from_compressed {
        fail("implausible decompressed size", anti_analysis);
    }

    let output_len = packet.decompressed_size as usize;
    let mut decompressed = Vec::new();
    if decompressed.try_reserve_exact(output_len).is_err() {
        fail("decompressed payload is too large", anti_analysis);
    }
    decompressed.resize(output_len, 0);
    let written = match decompress_into(&compressed_data, &mut decompressed) {
        Ok(written) => written,
        Err(_) => fail("decompression failed", anti_analysis),
    };
    if written != output_len {
        fail("decompressed size mismatch", anti_analysis);
    }
    if !validate_keyed_blake3(&mac_key, &decompressed, &packet.original_mac) {
        fail("payload authentication failed", anti_analysis);
    }

    execute(&decompressed, &argv, &envp, anti_analysis);
}

fn parse_footer(data: &[u8]) -> Footer {
    let minimum = HASH_SIZE + FOOTER_SIZE;
    if data.len() < minimum {
        die("packed file is too small");
    }
    let start = data.len() - minimum;
    if &data[start..start + 8] != MAGIC {
        die("missing rPack format magic");
    }
    let version = u16::from_le_bytes(data[start + 8..start + 10].try_into().unwrap());
    if version != FORMAT_VERSION {
        die(&format!("unsupported rPack format version {version}"));
    }
    let flags = u16::from_le_bytes(data[start + 10..start + 12].try_into().unwrap());
    Footer { flags }
}

fn verify_self_hash(data: &[u8]) -> bool {
    let split = match data.len().checked_sub(HASH_SIZE) {
        Some(value) => value,
        None => return false,
    };
    let expected: [u8; 32] = data[split..].try_into().unwrap();
    validate_blake3(&data[..split], &expected)
}

fn parse_packet<'a>(data: &'a [u8], anti: bool) -> Packet<'a> {
    let trailer = HASH_SIZE + FOOTER_SIZE + HASHES_SIZE + SIZES_SIZE;
    if data.len() < trailer {
        fail("packed file is truncated", anti);
    }

    let sizes_start = data.len() - HASH_SIZE - FOOTER_SIZE - HASHES_SIZE - SIZES_SIZE;
    let hashes_start = sizes_start + SIZES_SIZE;
    let sizes = &data[sizes_start..sizes_start + SIZES_SIZE];
    let read_size = |index: usize| -> u64 {
        u64::from_le_bytes(sizes[index * 8..index * 8 + 8].try_into().unwrap())
    };

    let encrypted_size = read_size(0);
    let a1_size = read_size(1);
    let a2_size = read_size(2);
    let white_size = read_size(3);
    let decompressed_size = read_size(4);

    if encrypted_size == 0 || encrypted_size % 16 != 0 || encrypted_size < 32 {
        fail("invalid encrypted payload size", anti);
    }
    if a1_size == 0 || a2_size == 0 || white_size == 0 {
        fail("invalid metadata size", anti);
    }

    let white_start = match sizes_start.checked_sub(white_size as usize) {
        Some(value) => value,
        None => fail("invalid white-box size", anti),
    };
    let a2_start = match white_start.checked_sub(a2_size as usize) {
        Some(value) => value,
        None => fail("invalid a2 size", anti),
    };
    let a1_start = match a2_start.checked_sub(a1_size as usize) {
        Some(value) => value,
        None => fail("invalid a1 size", anti),
    };
    let encrypted_start = match a1_start.checked_sub(encrypted_size as usize) {
        Some(value) => value,
        None => fail("invalid encrypted payload size", anti),
    };
    if encrypted_start < 64 {
        fail("invalid section layout", anti);
    }

    let mut original_mac = [0u8; 32];
    let mut compressed_mac = [0u8; 32];
    let mut key_hash = [0u8; 32];
    let mut sizes_mac = [0u8; 32];
    original_mac.copy_from_slice(&data[hashes_start..hashes_start + 32]);
    compressed_mac.copy_from_slice(&data[hashes_start + 32..hashes_start + 64]);
    key_hash.copy_from_slice(&data[hashes_start + 64..hashes_start + 96]);
    sizes_mac.copy_from_slice(&data[hashes_start + 96..hashes_start + 128]);

    Packet {
        encrypted: &data[encrypted_start..a1_start],
        a1: &data[a1_start..a2_start],
        a2: &data[a2_start..white_start],
        white: &data[white_start..sizes_start],
        decompressed_size,
        original_mac,
        compressed_mac,
        key_hash,
        sizes,
        sizes_mac,
    }
}

fn decode<T: serde::de::DeserializeOwned>(bytes: &[u8], anti: bool, what: &str) -> T {
    let options = bincode::DefaultOptions::new()
        .with_fixint_encoding()
        .allow_trailing_bytes()
        .with_limit(bytes.len() as u64);
    match options.deserialize(bytes) {
        Ok(value) => value,
        Err(_) => fail(&format!("cannot deserialize {what}"), anti),
    }
}

fn validate_whitebox(white: &WhiteData, a1: &NTRUVector, a2: &NTRUVector, anti: bool) {
    let shapes_ok = a1.degree == WB_DEGREE
        && a2.degree == WB_DEGREE
        && a1.modulus == WB_MODULUS
        && a2.modulus == WB_MODULUS
        && a1.vector.len() == WB_DEGREE
        && a2.vector.len() == WB_DEGREE
        && !a1.ntt
        && !a2.ntt
        && white.k == WB_K
        && white.beta.len() == WB_K
        && white.beta_p.len() == WB_K
        && white.beta.iter().all(|&v| v > 0)
        && white.beta_p.iter().all(|&v| v > 0)
        && white.mask.len() == WB_DEGREE
        && white.rotate < WB_DEGREE
        && white.chal <= 2
        && white.fb.len() == WB_DEGREE
        && white.sb.len() == WB_DEGREE
        && tables_are_32x32(&white.fb, WB_DEGREE)
        && tables_are_32x32(&white.sb, WB_DEGREE)
        && (0..WB_DEGREE).all(|i| white.fb.contains_key(&format!("fb_dim_{i}")))
        && (0..WB_DEGREE).all(|i| white.sb.contains_key(&format!("sb_dim_{i}")))
        && a1.verify_checksum()
        && a2.verify_checksum()
        && compute_crt_checksum(&white.beta) == white.beta_checksum
        && compute_crt_checksum(&white.beta_p) == white.beta_p_checksum
        && compute_crt_checksum(&white.mask) == white.mask_checksum;

    if !shapes_ok {
        fail("invalid white-box parameters", anti);
    }

    let mut all_data = Vec::with_capacity(6);
    all_data.extend_from_slice(&[white.root, white.unroot, white.ninv]);
    all_data.extend_from_slice(&[white.k as i64, white.rotate as i64, white.chal as i64]);
    if compute_crt_checksum(&all_data) != white.data_checksum {
        fail("white-box parameter checksum failed", anti);
    }
}

fn tables_are_32x32(
    tables: &std::collections::BTreeMap<String, Vec<Vec<i64>>>,
    degree: usize,
) -> bool {
    tables.len() == degree
        && tables
            .values()
            .all(|table| table.len() == 32 && table.iter().all(|row| row.len() == 32))
}

fn bits_to_key(bits: &ndarray::Array1<i64>) -> [u8; 16] {
    let mut key = [0u8; 16];
    for (i, slot) in key.iter_mut().enumerate() {
        for j in 0..8 {
            let bit = bits[i * 8 + j].rem_euclid(2) as u8;
            *slot |= bit << j;
        }
    }
    key
}

fn collect_arguments() -> Result<Vec<CString>, String> {
    if let Ok(cmdline) = fs::read("/proc/self/cmdline") {
        if cmdline.is_empty() {
            return Ok(Vec::new());
        }
        let mut parts: Vec<&[u8]> = cmdline.split(|&b| b == 0).collect();
        if parts.last().is_some_and(|part| part.is_empty()) {
            parts.pop();
        }
        let mut result = Vec::with_capacity(parts.len());
        for part in parts {
            result
                .push(CString::new(part).map_err(|_| "argument contains a NUL byte".to_string())?);
        }
        return Ok(result);
    }

    let mut result = Vec::new();
    for arg in env::args_os() {
        result.push(
            CString::new(arg.as_bytes()).map_err(|_| "argument contains a NUL byte".to_string())?,
        );
    }
    if result.is_empty() {
        result.push(CString::new("rpack").unwrap());
    }
    Ok(result)
}

fn collect_environment() -> Result<Vec<CString>, String> {
    let mut result = Vec::new();
    unsafe {
        let mut cursor = environ;
        while !(*cursor).is_null() {
            let entry = CStr::from_ptr(*cursor).to_bytes();
            result.push(CString::new(entry).map_err(|_| "environment contains a NUL byte")?);
            cursor = cursor.add(1);
        }
    }
    Ok(result)
}

fn read_self() -> Result<Vec<u8>, String> {
    let mut file = File::open("/proc/self/exe")
        .or_else(|_| env::current_exe().and_then(File::open))
        .map_err(|e| format!("cannot open own executable: {e}"))?;
    let mut data = Vec::new();
    use std::io::Read;
    file.read_to_end(&mut data)
        .map_err(|e| format!("cannot read own executable: {e}"))?;
    Ok(data)
}

fn set_process_name(argv: &[CString]) {
    let name = argv.first().map(|arg| arg.as_bytes()).unwrap_or(b"rpack");
    let base = name.rsplit(|&b| b == b'/').next().unwrap_or(name);
    let base = &base[..base.len().min(15)];
    let name = CString::new(base).unwrap_or_else(|_| CString::new("rpack").unwrap());
    unsafe {
        libc::prctl(libc::PR_SET_NAME, name.as_ptr(), 0, 0, 0);
    }
}

fn try_exec(file: &File, argv: &[CString], envp: &[CString]) -> Option<i32> {
    let fd = file.as_raw_fd();
    let mut argv_ptrs: Vec<*const libc::c_char> = argv.iter().map(|s| s.as_ptr()).collect();
    argv_ptrs.push(ptr::null());
    let mut envp_ptrs: Vec<*const libc::c_char> = envp.iter().map(|s| s.as_ptr()).collect();
    envp_ptrs.push(ptr::null());

    unsafe {
        libc::fexecve(fd, argv_ptrs.as_ptr(), envp_ptrs.as_ptr());
    }
    let path = format!("/proc/self/fd/{fd}\0");
    let result = unsafe {
        libc::syscall(
            libc::SYS_execve,
            path.as_ptr(),
            argv_ptrs.as_ptr(),
            envp_ptrs.as_ptr(),
        )
    };
    if result < 0 {
        std::io::Error::last_os_error().raw_os_error()
    } else {
        None
    }
}

fn execute(data: &[u8], argv: &[CString], envp: &[CString], anti: bool) -> ! {
    unsafe {
        let original = std::ptr::addr_of!(ORIGINAL_SIGPIPE);
        if let Some(action) = &*original {
            libc::sigaction(libc::SIGPIPE, action, std::ptr::null_mut());
        } else {
            libc::signal(libc::SIGPIPE, libc::SIG_DFL);
        }
    }
    let memfd_name = argv
        .first()
        .map(|arg| memfd_name_from(arg.as_bytes()))
        .unwrap_or_else(|| "rpack".to_string());
    let (file, was_memfd) = match create_memfd(data, &memfd_name) {
        Ok(prepared) => prepared,
        Err(message) => fail(&message, anti),
    };

    let errno = try_exec(&file, argv, envp);
    drop(file);
    let memfd_denied = matches!(
        errno,
        Some(libc::EACCES) | Some(libc::EPERM) | Some(libc::ENOSYS)
    );
    if was_memfd && memfd_denied {
        if let Ok(staged) = create_staging_file(data) {
            try_exec(&staged, argv, envp);
        }
    }
    fail("cannot execute the payload", anti);
}

fn memfd_name_from(argv0: &[u8]) -> String {
    let base = argv0.rsplit(|&b| b == b'/').next().unwrap_or(argv0);
    let base = &base[..base.len().min(200)];
    let mut name = String::from_utf8_lossy(base).into_owned();
    while name.len() > 200 {
        name.pop();
    }
    if name.is_empty() {
        "rpack".to_string()
    } else {
        name
    }
}

fn write_staged(file: &mut File, data: &[u8]) -> Result<(), String> {
    file.write_all(data)
        .map_err(|e| format!("cannot write payload: {e}"))?;
    file.flush()
        .map_err(|e| format!("cannot flush payload: {e}"))
}

fn reopen_read_only(fd: libc::c_int) -> Result<File, String> {
    let path = CString::new(format!("/proc/self/fd/{fd}")).unwrap();
    let read_fd = unsafe { libc::open(path.as_ptr(), libc::O_RDONLY | libc::O_CLOEXEC) };
    if read_fd < 0 {
        return Err(format!(
            "cannot reopen staged payload: {}",
            std::io::Error::last_os_error()
        ));
    }
    Ok(unsafe { File::from_raw_fd(read_fd) })
}

fn directory_is_noexec(directory: &std::path::Path) -> bool {
    let name = match CString::new(directory.as_os_str().as_bytes()) {
        Ok(name) => name,
        Err(_) => return true,
    };
    let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(name.as_ptr(), &mut stats) } != 0 {
        return false;
    }
    stats.f_flag & (libc::ST_NOEXEC as libc::c_ulong) != 0
}

fn create_staging_in(directory: &std::path::Path, data: &[u8]) -> Result<File, String> {
    let directory_name = CString::new(directory.as_os_str().as_bytes())
        .map_err(|_| "invalid temporary directory".to_string())?;
    let directory_fd = unsafe {
        libc::open(
            directory_name.as_ptr(),
            libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC,
        )
    };
    if directory_fd < 0 {
        return Err(format!(
            "cannot open {}: {}",
            directory.display(),
            std::io::Error::last_os_error()
        ));
    }
    let _directory_file = unsafe { File::from_raw_fd(directory_fd) };

    let fd = unsafe {
        libc::openat(
            directory_fd,
            b".\0".as_ptr().cast(),
            libc::O_WRONLY | libc::O_TMPFILE | libc::O_CLOEXEC,
            0o700 as libc::mode_t,
        )
    };
    if fd >= 0 {
        let mut file = unsafe { File::from_raw_fd(fd) };
        write_staged(&mut file, data)?;
        file.set_permissions(std::fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("cannot set payload permissions: {e}"))?;
        let read_file = reopen_read_only(file.as_raw_fd())?;
        drop(file);
        return Ok(read_file);
    }

    create_named_staged(directory_fd, directory, data)
}

fn create_named_staged(
    directory_fd: libc::c_int,
    directory: &std::path::Path,
    data: &[u8],
) -> Result<File, String> {
    for _ in 0..64 {
        let name = format!(
            ".rpack-{:x}-{:x}",
            process::id(),
            STAGE_COUNTER.fetch_add(1, Ordering::Relaxed)
        );
        let name = CString::new(name).unwrap();
        let fd = unsafe {
            libc::openat(
                directory_fd,
                name.as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC,
                0o700 as libc::mode_t,
            )
        };
        if fd < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::EEXIST) {
                continue;
            }
            return Err(format!(
                "cannot create staged payload in {}: {error}",
                directory.display()
            ));
        }
        // Unlink before writing so the plaintext is never reachable by name.
        if unsafe { libc::unlinkat(directory_fd, name.as_ptr(), 0) } != 0 {
            let first = std::io::Error::last_os_error();
            if first.raw_os_error() == Some(libc::ENOENT) {
                // The name is already gone; the open fd is still usable.
            } else if unsafe { libc::unlinkat(directory_fd, name.as_ptr(), 0) } != 0 {
                let second = std::io::Error::last_os_error();
                if second.raw_os_error() != Some(libc::ENOENT) {
                    unsafe {
                        libc::close(fd);
                    }
                    return Err(format!(
                        "cannot unlink staged payload {}: {first}; retry: {second}",
                        directory
                            .join(String::from_utf8_lossy(name.to_bytes()).as_ref())
                            .display()
                    ));
                }
                // The retry found the name already gone; the fd is still valid.
            }
        }
        let mut file = unsafe { File::from_raw_fd(fd) };
        write_staged(&mut file, data)?;
        file.set_permissions(std::fs::Permissions::from_mode(0o700))
            .map_err(|e| format!("cannot set payload permissions: {e}"))?;
        let read_file = reopen_read_only(file.as_raw_fd())?;
        drop(file);
        return Ok(read_file);
    }

    Err(format!(
        "cannot create staged payload in {}: too many collisions",
        directory.display()
    ))
}

fn create_staging_file(data: &[u8]) -> Result<File, String> {
    let mut candidates: Vec<std::path::PathBuf> = Vec::new();
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.to_path_buf());
        }
    }
    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd);
    }
    candidates.push(env::temp_dir());
    candidates.push(std::path::PathBuf::from("/dev/shm"));

    let mut seen = Vec::new();
    let mut errors = Vec::new();
    for directory in candidates {
        if seen.iter().any(|seen| seen == &directory) {
            continue;
        }
        seen.push(directory.clone());
        if directory_is_noexec(&directory) {
            continue;
        }
        match create_staging_in(&directory, data) {
            Ok(file) => return Ok(file),
            Err(error) => errors.push(error),
        }
    }

    Err(format!(
        "cannot stage executable payload ({})",
        errors.join("; ")
    ))
}

fn create_memfd(data: &[u8], name: &str) -> Result<(File, bool), String> {
    const MFD_EXEC: libc::c_uint = 0x0010;
    let name = CString::new(name).unwrap_or_else(|_| CString::new("rpack").unwrap());
    let base_flags = libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING;
    let mut fd = unsafe { libc::memfd_create(name.as_ptr(), base_flags | MFD_EXEC) };
    if fd < 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::EINVAL) {
        fd = unsafe { libc::memfd_create(name.as_ptr(), base_flags) };
    }
    if fd < 0 {
        let error = std::io::Error::last_os_error();
        return create_staging_file(data)
            .map(|file| (file, false))
            .map_err(|staging| format!("memfd_create failed: {error}; {staging}"));
    }

    let mut file = unsafe { File::from_raw_fd(fd) };
    if let Err(error) = write_staged(&mut file, data) {
        drop(file);
        return create_staging_file(data)
            .map(|file| (file, false))
            .map_err(|staging| format!("{error}; {staging}"));
    }

    let seals = libc::F_SEAL_WRITE | libc::F_SEAL_GROW | libc::F_SEAL_SHRINK | libc::F_SEAL_SEAL;
    if unsafe { libc::fcntl(fd, libc::F_ADD_SEALS, seals) } != 0 {
        let error = std::io::Error::last_os_error();
        drop(file);
        return create_staging_file(data)
            .map(|file| (file, false))
            .map_err(|staging| format!("cannot seal payload: {error}; {staging}"));
    }
    Ok((file, true))
}

fn die(message: &str) -> ! {
    let _ = writeln!(std::io::stderr(), "rpack: {message}");
    process::exit(1);
}

fn fail(message: &str, anti: bool) -> ! {
    if anti {
        bait();
    }
    die(message)
}

fn bait() -> ! {
    let argv = [CString::new("bigmonke").unwrap()];
    let envp: [CString; 0] = [];
    execute(BIGMONKE_BYTES, &argv, &envp, false);
}

fn run_anti_analysis() {
    let checks: Vec<(fn() -> bool, f32)> = vec![
        (check_hypervisor_flag, 1.5),
        (check_cpuid, 1.5),
        (check_vm_files, 1.0),
        (check_mac_address, 1.0),
        (check_disk_size, 1.0),
        (check_virtio_devices, 1.0),
        (is_being_traced, 3.0),
    ];

    let mut score = 0.0;
    for (check, weight) in checks {
        if check() {
            score += weight;
        }
    }
    if score >= 3.0 {
        bait();
    }
}

fn is_being_traced() -> bool {
    let contents = match fs::read("/proc/self/status") {
        Ok(contents) => contents,
        Err(_) => return false,
    };
    for line in contents.split(|&b| b == b'\n') {
        if line.starts_with(b"TracerPid:") {
            let value = line[10..]
                .iter()
                .copied()
                .filter(|b| b.is_ascii_digit())
                .collect::<Vec<_>>();
            let text = String::from_utf8_lossy(&value);
            return text.parse::<i32>().map(|pid| pid != 0).unwrap_or(false);
        }
    }
    false
}

fn check_hypervisor_flag() -> bool {
    fs::read("/proc/cpuinfo")
        .map(|contents| {
            contents.split(|&b| b == b'\n').any(|line| {
                line.starts_with(b"flags") && line.windows(10).any(|w| w == b"hypervisor")
            })
        })
        .unwrap_or(false)
}

#[cfg(target_arch = "x86_64")]
fn check_cpuid() -> bool {
    // CPUID leaf 1, ECX bit 31: hypervisor present.
    std::arch::x86_64::__cpuid(1).ecx & (1 << 31) != 0
}

#[cfg(not(target_arch = "x86_64"))]
fn check_cpuid() -> bool {
    false
}

fn check_vm_files() -> bool {
    ["/usr/lib/vmware-tools", "/dev/virtio-ports"]
        .iter()
        .any(|path| Path::new(path).exists())
}

fn check_mac_address() -> bool {
    let prefixes: [&[u8]; 7] = [
        b"00:05:69",
        b"00:0C:29",
        b"00:50:56",
        b"52:54:00",
        b"08:00:27",
        b"00:15:5D",
        b"00:16:3E",
    ];
    let entries = match fs::read_dir("/sys/class/net") {
        Ok(entries) => entries,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        // Ignore bridges/taps/veths: only physical NICs have a device link.
        if !path.join("device").exists() {
            continue;
        }
        if let Ok(mac) = fs::read_to_string(path.join("address")) {
            let mac = mac.trim().to_ascii_uppercase();
            if prefixes
                .iter()
                .any(|prefix| mac.as_bytes().starts_with(prefix))
            {
                return true;
            }
        }
    }
    false
}

fn check_disk_size() -> bool {
    fs::read("/proc/partitions")
        .map(|contents| {
            contents.split(|&b| b == b'\n').any(|line| {
                line.windows(3).any(|w| w == b"vda") || line.windows(4).any(|w| w == b"xvda")
            })
        })
        .unwrap_or(false)
}

fn check_virtio_devices() -> bool {
    Path::new("/sys/bus/virtio/devices").exists()
        && fs::read_dir("/sys/bus/virtio/devices")
            .map(|mut entries| entries.next().is_some())
            .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn staging_file_roundtrip() {
        let mut file = create_staging_file(b"hello staged payload").unwrap();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "hello staged payload");
    }

    #[test]
    fn memfd_name_is_bounded() {
        let input = vec![0xff; 300];
        assert!(memfd_name_from(&input).len() <= 200);
        assert_eq!(memfd_name_from(b"/usr/bin/tool"), "tool");
    }
}

#[cfg(test)]
mod staging_tests {
    use super::*;
    use std::io::Read;

    #[test]
    fn named_staged_file_is_unlinked() {
        let directory = env::temp_dir().join(format!("rpack-stage-{}", process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let before = std::fs::read_dir(&directory).unwrap().count();
        let name = CString::new(directory.as_os_str().as_bytes()).unwrap();
        let dir_fd = unsafe { libc::open(name.as_ptr(), libc::O_PATH | libc::O_DIRECTORY) };
        assert!(dir_fd >= 0);
        let mut file = create_named_staged(dir_fd, &directory, b"staged").unwrap();
        let during = std::fs::read_dir(&directory).unwrap().count();
        let mut contents = String::new();
        file.read_to_string(&mut contents).unwrap();
        assert_eq!(contents, "staged");
        assert_eq!(before, during, "staged file was visible on disk");
        unsafe { libc::close(dir_fd) };
        std::fs::remove_dir_all(&directory).unwrap();
    }
}
