use std::env;
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::os::unix::io::{AsRawFd, FromRawFd};
use std::path::{Path, PathBuf};
use std::process;

use aes::AES128;
use bincode;
use checksum::{compute_blake3, compute_keyed_blake3, derive_mac_key, hash_to_hex};
use lz4_flex::compress;
use ndarray::Array1;
use whitebox::{create_whitebox, decrypt_message, encrypt_func};

const STUB_DATA: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/stub.bin"));

const MAGIC: &[u8; 8] = b"RPACK001";
const FORMAT_VERSION: u16 = 2;
const FLAG_ANTI_VM: u16 = 1;
const HASH_SIZE: usize = 32;
const FOOTER_SIZE: usize = 16;
const MAX_KEY_ATTEMPTS: usize = 25;
const MAX_DECOMPRESSED: u64 = 2 * 1024 * 1024 * 1024;
const MAX_WHITEBOX_ATTEMPTS: usize = 3;

struct Options {
    input: PathBuf,
    output: PathBuf,
    anti_vm: bool,
    quiet: bool,
}

fn main() {
    let options = match parse_args() {
        Ok(Some(options)) => options,
        Ok(None) => return,
        Err(message) => {
            let _ = writeln!(std::io::stderr(), "rpack: {message}");
            process::exit(1);
        }
    };
    if let Err(message) = run(&options) {
        let _ = writeln!(std::io::stderr(), "rpack: {message}");
        process::exit(1);
    }
}

fn parse_args() -> Result<Option<Options>, String> {
    let mut positional = Vec::new();
    let mut anti_vm = false;
    let mut quiet = false;
    let mut literal = false;
    let mut args = env::args_os().skip(1);

    for arg in args.by_ref() {
        if !literal {
            let text = arg.to_string_lossy();
            match text.as_ref() {
                "--" => {
                    literal = true;
                    continue;
                }
                "-h" | "--help" => {
                    print_usage();
                    return Ok(None);
                }
                "-V" | "--version" => {
                    let _ = writeln!(std::io::stdout(), "rpack {}", env!("CARGO_PKG_VERSION"));
                    return Ok(None);
                }
                "-q" | "--quiet" => {
                    quiet = true;
                    continue;
                }
                "--anti-vm" => {
                    anti_vm = true;
                    continue;
                }
                value if value.starts_with('-') && value.len() > 1 => {
                    return Err(format!("unknown option: {value}"));
                }
                _ => {}
            }
        }
        positional.push(PathBuf::from(arg));
    }

    if positional.len() != 2 {
        return Err(
            "usage: rpack [--anti-vm] [--quiet] <input_binary> <output_packed_binary>".into(),
        );
    }

    Ok(Some(Options {
        input: positional.remove(0),
        output: positional.remove(0),
        anti_vm,
        quiet,
    }))
}

fn print_usage() {
    let _ = writeln!(
        std::io::stdout(),
        "rpack {}\n\
         \n\
         Usage: rpack [OPTIONS] <input_binary> <output_packed_binary>\n\
         \n\
         Options:\n\
           --anti-vm   Enable anti-VM checks in the packed runtime\n\
           -q, --quiet Suppress progress messages\n\
           -h, --help  Print this help\n\
           -V, --version  Print the version",
        env!("CARGO_PKG_VERSION")
    );
}

fn run(options: &Options) -> Result<(), String> {
    let input_file = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(&options.input)
        .map_err(|e| format!("cannot open {}: {e}", options.input.display()))?;
    let metadata = input_file
        .metadata()
        .map_err(|e| format!("cannot stat {}: {e}", options.input.display()))?;
    if !metadata.file_type().is_file() {
        return Err("input must be a regular file".into());
    }
    if metadata.len() > MAX_DECOMPRESSED {
        return Err("input is larger than the 2 GiB limit".into());
    }
    let input_mode = metadata.permissions().mode();

    let mut input_data = Vec::new();
    input_file
        .take(MAX_DECOMPRESSED + 1)
        .read_to_end(&mut input_data)
        .map_err(|e| format!("cannot read {}: {e}", options.input.display()))?;
    if input_data.len() as u64 > MAX_DECOMPRESSED {
        return Err("input is larger than the 2 GiB limit".into());
    }

    validate_elf(&input_data)?;

    if is_packed(&input_data) {
        return Err("input is already an rPack binary".into());
    }

    let status = |message: &str| {
        if !options.quiet {
            let _ = writeln!(std::io::stderr(), "[*] {message}");
        }
    };

    status("generating white-box data");
    let mut white_data = None;
    let mut public_data = None;
    let mut key_material = None;

    for _ in 0..MAX_WHITEBOX_ATTEMPTS {
        let (public, white) = create_whitebox();
        let mut message_bits = vec![0i64; public.degree];

        for _ in 0..MAX_KEY_ATTEMPTS {
            let key = AES128::generate_key();
            for (i, bit) in key_bits(&key).into_iter().enumerate() {
                message_bits[i] = bit;
            }
            let message = Array1::from_vec(message_bits.clone());
            let (a1, a2) = encrypt_func(
                &message,
                &public.pka,
                &public.pkb,
                public.degree,
                public.modulus,
            );
            let recovered = decrypt_message(&white, &a1, &a2, public.degree, public.modulus);
            if bits_to_key(recovered.as_slice().unwrap()) == key {
                white_data = Some(white);
                public_data = Some(public);
                key_material = Some((key, a1, a2));
                break;
            }
        }

        if key_material.is_some() {
            break;
        }
    }

    let (key, a1, a2) = key_material.ok_or("could not generate a verifiable white-box key")?;
    let white = white_data.unwrap();
    let _public = public_data.unwrap();

    status("encrypting payload");
    let compressed_data = compress(&input_data);
    let mac_key = derive_mac_key(&key);
    let original_mac = compute_keyed_blake3(&mac_key, &input_data);
    let compressed_mac = compute_keyed_blake3(&mac_key, &compressed_data);
    let aes_key_hash = compute_blake3(&key);

    let aes = AES128::new(&key);
    let encrypted_data = aes.encrypt_cbc(&compressed_data);
    let encrypted_size = encrypted_data.len() as u64;
    let decompressed_size = input_data.len() as u64;

    let serialized_a1 = bincode::serialize(&a1).map_err(|e| format!("serialize a1: {e}"))?;
    let serialized_a2 = bincode::serialize(&a2).map_err(|e| format!("serialize a2: {e}"))?;
    let serialized_white =
        bincode::serialize(&white).map_err(|e| format!("serialize white-box data: {e}"))?;

    status("packing");
    let mut packed_data = STUB_DATA.to_vec();
    packed_data.extend_from_slice(&encrypted_data);
    packed_data.extend_from_slice(&serialized_a1);
    packed_data.extend_from_slice(&serialized_a2);
    packed_data.extend_from_slice(&serialized_white);

    let mut sizes = Vec::with_capacity(40);
    sizes.extend_from_slice(&encrypted_size.to_le_bytes());
    sizes.extend_from_slice(&(serialized_a1.len() as u64).to_le_bytes());
    sizes.extend_from_slice(&(serialized_a2.len() as u64).to_le_bytes());
    sizes.extend_from_slice(&(serialized_white.len() as u64).to_le_bytes());
    sizes.extend_from_slice(&decompressed_size.to_le_bytes());
    let sizes_mac = compute_keyed_blake3(&mac_key, &sizes);
    packed_data.extend_from_slice(&sizes);

    packed_data.extend_from_slice(&original_mac);
    packed_data.extend_from_slice(&compressed_mac);
    packed_data.extend_from_slice(&aes_key_hash);
    packed_data.extend_from_slice(&sizes_mac);

    packed_data.extend_from_slice(MAGIC);
    packed_data.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    let flags = if options.anti_vm { FLAG_ANTI_VM } else { 0 };
    packed_data.extend_from_slice(&flags.to_le_bytes());
    packed_data.extend_from_slice(&0u32.to_le_bytes());

    let final_hash = compute_blake3(&packed_data);
    packed_data.extend_from_slice(&final_hash);

    let mode = ((input_mode & 0o777) | 0o100) & !current_umask();
    write_output(&options.output, &packed_data, mode)?;

    if !options.quiet {
        let _ = writeln!(
            std::io::stderr(),
            "[*] packed binary created at {}",
            options.output.display()
        );
        let _ = writeln!(
            std::io::stderr(),
            "[*] original size: {decompressed_size} bytes"
        );
        let _ = writeln!(
            std::io::stderr(),
            "[*] packed size:   {} bytes",
            packed_data.len()
        );
        let _ = writeln!(
            std::io::stderr(),
            "[*] final checksum: {}",
            hash_to_hex(&final_hash)
        );
    }
    Ok(())
}

fn current_umask() -> u32 {
    unsafe {
        let mask = libc::umask(0);
        libc::umask(mask);
        mask as u32
    }
}

fn write_output(path: &Path, data: &[u8], mode: u32) -> Result<(), String> {
    if path.as_os_str().as_bytes().last() == Some(&b'/') {
        return Err(format!(
            "output path must not end with '/': {}",
            path.display()
        ));
    }
    let directory = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| format!("invalid output path: {}", path.display()))?;
    let output_name = CString::new(name.as_bytes())
        .map_err(|_| format!("invalid output path: {}", path.display()))?;
    let directory_name = CString::new(directory.as_os_str().as_bytes())
        .map_err(|_| format!("invalid output directory: {}", directory.display()))?;
    let directory_fd = unsafe {
        libc::open(
            directory_name.as_ptr(),
            libc::O_PATH | libc::O_DIRECTORY | libc::O_CLOEXEC,
        )
    };
    if directory_fd < 0 {
        return Err(format!(
            "cannot open output directory {}: {}",
            directory.display(),
            std::io::Error::last_os_error()
        ));
    }
    let _directory_file = unsafe { File::from_raw_fd(directory_fd) };

    // Prefer an unnamed temporary file: it cannot leak before linkat. After
    // linkat there is a small named window before renameat (and the named
    // fallback below can leak on a signal during the write).
    let tmp_fd = unsafe {
        libc::openat(
            directory_fd,
            b".\0".as_ptr().cast(),
            libc::O_WRONLY | libc::O_TMPFILE | libc::O_CLOEXEC,
            0o600 as libc::mode_t,
        )
    };
    if tmp_fd >= 0 {
        let mut file = unsafe { File::from_raw_fd(tmp_fd) };
        let prepared = (|| -> std::io::Result<()> {
            file.write_all(data)?;
            file.sync_all()?;
            file.set_permissions(fs::Permissions::from_mode(mode))
        })();
        if let Err(error) = prepared {
            return Err(format!("cannot write {}: {error}", path.display()));
        }

        let temp_name = CString::new(format!(".rpack-{:016x}.tmp", rand::random::<u64>())).unwrap();
        let mut linked = unsafe {
            libc::linkat(
                file.as_raw_fd(),
                b"\0".as_ptr().cast(),
                directory_fd,
                temp_name.as_ptr(),
                libc::AT_EMPTY_PATH,
            )
        } == 0;
        if !linked {
            // Kernels before 6.10 require CAP_DAC_READ_SEARCH for
            // linkat(AT_EMPTY_PATH); linking through /proc/self/fd works
            // unprivileged and avoids rewriting the whole payload.
            let proc_path = CString::new(format!("/proc/self/fd/{}", file.as_raw_fd())).unwrap();
            linked = unsafe {
                libc::linkat(
                    libc::AT_FDCWD,
                    proc_path.as_ptr(),
                    directory_fd,
                    temp_name.as_ptr(),
                    libc::AT_SYMLINK_FOLLOW,
                )
            } == 0;
        }
        drop(file);
        if linked {
            if unsafe {
                libc::renameat(
                    directory_fd,
                    temp_name.as_ptr(),
                    directory_fd,
                    output_name.as_ptr(),
                )
            } != 0
            {
                let error = std::io::Error::last_os_error();
                unsafe {
                    libc::unlinkat(directory_fd, temp_name.as_ptr(), 0);
                }
                return Err(format!("cannot write {}: {error}", path.display()));
            }
            return Ok(());
        }
        // Some kernels/filesystems reject linkat(AT_EMPTY_PATH); fall back to
        // the named O_CREAT|O_EXCL path below.
    }

    let mut last_error = None;
    for _ in 0..64 {
        let temp_name = format!(".rpack-{:016x}.tmp", rand::random::<u64>());
        let temp_c = CString::new(temp_name.as_bytes()).unwrap();
        let fd = unsafe {
            libc::openat(
                directory_fd,
                temp_c.as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_EXCL | libc::O_CLOEXEC,
                0o600 as libc::mode_t,
            )
        };
        if fd < 0 {
            let error = std::io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::EEXIST) {
                last_error = Some(error);
                continue;
            }
            return Err(format!("cannot create temporary output: {error}"));
        }

        let mut file = unsafe { File::from_raw_fd(fd) };
        let result = (|| -> std::io::Result<()> {
            file.write_all(data)?;
            file.sync_all()?;
            file.set_permissions(fs::Permissions::from_mode(mode))?;
            drop(file);
            if unsafe {
                libc::renameat(
                    directory_fd,
                    temp_c.as_ptr(),
                    directory_fd,
                    output_name.as_ptr(),
                )
            } != 0
            {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        })();

        if result.is_err() {
            unsafe {
                libc::unlinkat(directory_fd, temp_c.as_ptr(), 0);
            }
        }
        return result.map_err(|e| format!("cannot write {}: {e}", path.display()));
    }

    Err(format!(
        "cannot create temporary output: {}",
        last_error
            .map(|e| e.to_string())
            .unwrap_or_else(|| "too many collisions".to_string())
    ))
}

fn key_bits(key: &[u8; 16]) -> Vec<i64> {
    key.iter()
        .flat_map(|byte| (0..8).map(move |i| ((byte >> i) & 1) as i64))
        .collect()
}

fn bits_to_key(bits: &[i64]) -> [u8; 16] {
    let mut key = [0u8; 16];
    for (i, slot) in key.iter_mut().enumerate() {
        for j in 0..8 {
            *slot |= ((bits[i * 8 + j].rem_euclid(2)) as u8) << j;
        }
    }
    key
}

fn is_packed(data: &[u8]) -> bool {
    if data.len() < HASH_SIZE + FOOTER_SIZE {
        return false;
    }
    let start = data.len() - HASH_SIZE - FOOTER_SIZE;
    &data[start..start + 8] == MAGIC
}

fn validate_elf(data: &[u8]) -> Result<(), String> {
    if data.len() < 64 {
        return Err("input is too small to be an ELF64 executable".into());
    }
    if &data[0..4] != b"\x7fELF" {
        return Err("input is not an ELF binary".into());
    }
    if data[4] != 2 {
        return Err("only 64-bit ELF binaries are supported".into());
    }
    if data[5] != 1 {
        return Err("only little-endian ELF binaries are supported".into());
    }
    if data[6] != 1 {
        return Err("unsupported ELF version".into());
    }

    let e_type = read_u16(data, 16)?;
    if e_type != 2 && e_type != 3 {
        return Err("only executable or PIE ELF binaries are supported".into());
    }
    let e_machine = read_u16(data, 18)?;
    if e_machine != 62 {
        return Err("only x86-64 ELF binaries are supported".into());
    }
    if read_u32(data, 20)? != 1 {
        return Err("unsupported ELF header version".into());
    }
    let e_entry = read_u64(data, 24)?;
    if e_entry == 0 {
        return Err("shared libraries are not supported".into());
    }

    let phoff = read_u64(data, 32)?;
    let phentsize = read_u16(data, 54)? as u64;
    let phnum = read_u16(data, 56)? as u64;
    if phnum == 0 || phentsize < 56 {
        return Err("ELF binary has no usable program header table".into());
    }
    let end = phoff
        .checked_add(phnum.checked_mul(phentsize).ok_or("ELF header overflow")?)
        .ok_or("ELF header overflow")?;
    if end > data.len() as u64 {
        return Err("ELF program header table is truncated".into());
    }

    let mut loadable = false;
    let mut dynamic = None;
    for i in 0..phnum {
        let offset = (phoff + i * phentsize) as usize;
        if offset + 56 > data.len() {
            return Err("ELF program header is truncated".into());
        }
        match read_u32(data, offset)? {
            1 => {
                let file_offset = read_u64(data, offset + 8)?;
                let file_size = read_u64(data, offset + 32)?;
                let mem_size = read_u64(data, offset + 40)?;
                if file_size > mem_size {
                    return Err("ELF segment file size exceeds memory size".into());
                }
                if file_size > 0 {
                    let end = file_offset
                        .checked_add(file_size)
                        .ok_or("ELF segment offset overflow")?;
                    if end > data.len() as u64 {
                        return Err("ELF segment is truncated".into());
                    }
                    loadable = true;
                }
            }
            2 => dynamic = Some((read_u64(data, offset + 8)?, read_u64(data, offset + 32)?)),
            _ => {}
        }
    }
    if !loadable {
        return Err("ELF binary has no loadable segment".into());
    }

    if e_type == 3 {
        if let Some((offset, size)) = dynamic {
            if !has_df_1_pie(data, offset, size)? && has_dt_soname(data, offset, size)? {
                return Err("shared libraries are not supported".into());
            }
        }
    }
    Ok(())
}

fn has_df_1_pie(data: &[u8], offset: u64, size: u64) -> Result<bool, String> {
    let start = usize::try_from(offset).map_err(|_| "ELF dynamic section is too large")?;
    let length = usize::try_from(size).map_err(|_| "ELF dynamic section is too large")?;
    let end = start
        .checked_add(length)
        .ok_or("ELF dynamic section overflow")?;
    if end > data.len() {
        return Err("ELF dynamic section is truncated".into());
    }
    let mut pos = start;
    while pos + 16 <= end {
        let tag = read_u64(data, pos)?;
        if tag == 0 {
            break;
        }
        let value = read_u64(data, pos + 8)?;
        if tag == 0x6fff_fffb && value & 0x0800_0000 != 0 {
            return Ok(true);
        }
        pos += 16;
    }
    Ok(false)
}

fn has_dt_soname(data: &[u8], offset: u64, size: u64) -> Result<bool, String> {
    let start = usize::try_from(offset).map_err(|_| "ELF dynamic section is too large")?;
    let length = usize::try_from(size).map_err(|_| "ELF dynamic section is too large")?;
    let end = start
        .checked_add(length)
        .ok_or("ELF dynamic section overflow")?;
    if end > data.len() {
        return Err("ELF dynamic section is truncated".into());
    }
    let mut pos = start;
    while pos + 16 <= end {
        let tag = read_u64(data, pos)?;
        if tag == 0 {
            break;
        }
        if tag == 14 {
            return Ok(true);
        }
        pos += 16;
    }
    Ok(false)
}

fn read_u16(data: &[u8], offset: usize) -> Result<u16, String> {
    data.get(offset..offset + 2)
        .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
        .ok_or_else(|| "truncated ELF header".into())
}

fn read_u32(data: &[u8], offset: usize) -> Result<u32, String> {
    data.get(offset..offset + 4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .ok_or_else(|| "truncated ELF header".into())
}

fn read_u64(data: &[u8], offset: usize) -> Result<u64, String> {
    data.get(offset..offset + 8)
        .map(|b| u64::from_le_bytes(b.try_into().unwrap()))
        .ok_or_else(|| "truncated ELF header".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_elf(e_type: u16, machine: u16) -> Vec<u8> {
        let mut data = vec![0u8; 64 + 56];
        data[0..4].copy_from_slice(b"\x7fELF");
        data[4] = 2;
        data[5] = 1;
        data[6] = 1;
        data[16..18].copy_from_slice(&e_type.to_le_bytes());
        data[18..20].copy_from_slice(&machine.to_le_bytes());
        data[20..24].copy_from_slice(&1u32.to_le_bytes());
        data[24..32].copy_from_slice(&0x400000u64.to_le_bytes());
        data[32..40].copy_from_slice(&64u64.to_le_bytes());
        data[54..56].copy_from_slice(&56u16.to_le_bytes());
        data[56..58].copy_from_slice(&1u16.to_le_bytes());
        data[64..68].copy_from_slice(&1u32.to_le_bytes());
        data[64 + 32..64 + 40].copy_from_slice(&16u64.to_le_bytes());
        data[64 + 40..64 + 48].copy_from_slice(&16u64.to_le_bytes());
        data
    }

    #[test]
    fn accepts_executable_elf() {
        assert!(validate_elf(&fake_elf(2, 62)).is_ok());
        assert!(validate_elf(&fake_elf(3, 62)).is_ok());
    }

    #[test]
    fn rejects_non_elf_and_wrong_arch() {
        assert!(validate_elf(b"Not an ELF file").is_err());
        assert!(validate_elf(&fake_elf(1, 62)).is_err());
        assert!(validate_elf(&fake_elf(2, 183)).is_err());
    }

    #[test]
    fn rejects_already_packed_magic() {
        let mut data = vec![0u8; HASH_SIZE + FOOTER_SIZE];
        let start = data.len() - HASH_SIZE - FOOTER_SIZE;
        data[start..start + 8].copy_from_slice(MAGIC);
        assert!(is_packed(&data));
    }
}
