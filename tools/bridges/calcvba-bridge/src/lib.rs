//! Isolated C-ABI staticlib bridge wrapping `calcvba-ovba` (`DnaCalc/CalcVBA.git` @ `8f658e99`)
//! for BloodCell's `pkg/calc_vba_bridge`.
//!
//! All 10 symbols follow the exact flat-buffer little-endian wire protocol in
//! `docs/design/calc_vba_bridge-audit.md` §4. Because release builds use `panic = "abort"`,
//! every pointer, length, UTF-8 slice, wire frame, and recursion depth is strictly validated
//! before calling into `calcvba-ovba`.

use calcvba_ovba::cfb::{Compound, EntryKind};
use calcvba_ovba::cfb_write::Node;
use calcvba_ovba::compress::DecompressError;
use calcvba_ovba::{SourceModule, SourceModuleKind, WriteError};
use std::mem::ManuallyDrop;

const STATUS_OK: i32 = 0;
const STATUS_BAD_INPUT: i32 = 5;
const MAX_WIRE_DEPTH: usize = 128;

/// Fixed-width `u64` buffer descriptor matching Blood's `@repr(C) @derive(Copy) struct BcOvbaBuf`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BcOvbaBuf {
    pub ptr: u64,
    pub len: u64,
    pub cap: u64,
}

impl BcOvbaBuf {
    const EMPTY: Self = Self {
        ptr: 0,
        len: 0,
        cap: 0,
    };
}

unsafe fn init_out(out: *mut BcOvbaBuf) -> Result<(), i32> {
    if out.is_null() {
        return Err(STATUS_BAD_INPUT);
    }
    // SAFETY: caller contract guarantees non-null valid writable pointer to BcOvbaBuf.
    unsafe {
        *out = BcOvbaBuf::EMPTY;
    }
    Ok(())
}

unsafe fn vec_into_buf(v: Vec<u8>, out: *mut BcOvbaBuf) -> Result<(), i32> {
    if v.is_empty() || v.capacity() == 0 {
        // SAFETY: `out` was already checked non-null by `init_out`.
        unsafe {
            *out = BcOvbaBuf::EMPTY;
        }
        return Ok(());
    }
    let Ok(len) = u64::try_from(v.len()) else {
        return Err(STATUS_BAD_INPUT);
    };
    let Ok(cap) = u64::try_from(v.capacity()) else {
        return Err(STATUS_BAD_INPUT);
    };
    let mut v = ManuallyDrop::new(v);
    let ptr = v.as_mut_ptr() as usize as u64;
    // SAFETY: `out` was already checked non-null by `init_out`.
    unsafe {
        *out = BcOvbaBuf { ptr, len, cap };
    }
    Ok(())
}

unsafe fn str_into_buf(s: &str, out: *mut BcOvbaBuf) {
    // SAFETY: `out` was already checked non-null by `init_out`.
    let _ = unsafe { vec_into_buf(s.as_bytes().to_vec(), out) };
}

unsafe fn slice_from_raw<'a>(ptr: *const u8, len: usize) -> Result<&'a [u8], &'static str> {
    if len == 0 {
        return Ok(&[]);
    }
    if ptr.is_null() || len > isize::MAX as usize {
        return Err("invalid input buffer");
    }
    // SAFETY: `len > 0`, `ptr` is non-null, `len <= isize::MAX`, caller guarantees readable bytes.
    Ok(unsafe { std::slice::from_raw_parts(ptr, len) })
}

unsafe fn str_from_raw<'a>(ptr: *const u8, len: usize) -> Result<&'a str, &'static str> {
    // SAFETY: same precondition as `slice_from_raw`.
    let bytes = unsafe { slice_from_raw(ptr, len) }?;
    std::str::from_utf8(bytes).map_err(|_| "invalid UTF-8 input")
}

struct Cursor<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, at: 0 }
    }

    fn read_u8(&mut self) -> Result<u8, &'static str> {
        let b = *self.bytes.get(self.at).ok_or("truncated wire u8")?;
        self.at += 1;
        Ok(b)
    }

    fn read_u32(&mut self) -> Result<u32, &'static str> {
        let end = self.at.checked_add(4).ok_or("wire offset overflow")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated wire u32")?;
        self.at = end;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn read_bytes(&mut self, len: u32) -> Result<&'a [u8], &'static str> {
        let len_usize = usize::try_from(len).map_err(|_| "wire length exceeds usize")?;
        let end = self
            .at
            .checked_add(len_usize)
            .ok_or("wire offset overflow")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated wire bytes")?;
        self.at = end;
        Ok(slice)
    }

    fn read_str(&mut self) -> Result<&'a str, &'static str> {
        let len = self.read_u32()?;
        let raw = self.read_bytes(len)?;
        std::str::from_utf8(raw).map_err(|_| "invalid UTF-8 in wire frame")
    }

    fn finish(self) -> Result<(), &'static str> {
        if self.at != self.bytes.len() {
            return Err("trailing bytes in wire frame");
        }
        Ok(())
    }
}

fn push_u32(buf: &mut Vec<u8>, val: usize) -> Result<(), &'static str> {
    let v = u32::try_from(val).map_err(|_| "wire length exceeds u32")?;
    buf.extend_from_slice(&v.to_le_bytes());
    Ok(())
}

fn decode_modules<'a>(wire: &'a [u8]) -> Result<Vec<SourceModule<'a>>, &'static str> {
    let mut cur = Cursor::new(wire);
    let count = cur.read_u32()?;
    let count_usize = usize::try_from(count).map_err(|_| "module count exceeds usize")?;
    let mut out = Vec::with_capacity(count_usize.min(2048));
    for _ in 0..count_usize {
        let kind = match cur.read_u8()? {
            0 => SourceModuleKind::Standard,
            1 => SourceModuleKind::Class,
            2 => SourceModuleKind::Workbook,
            3 => SourceModuleKind::Worksheet,
            _ => return Err("invalid module kind tag"),
        };
        let name = cur.read_str()?;
        let source = cur.read_str()?;
        out.push(SourceModule { name, kind, source });
    }
    cur.finish()?;
    Ok(out)
}

fn decode_paths<'a>(wire: &'a [u8]) -> Result<Vec<&'a str>, &'static str> {
    let mut cur = Cursor::new(wire);
    let count = cur.read_u32()?;
    let count_usize = usize::try_from(count).map_err(|_| "path count exceeds usize")?;
    let mut out = Vec::with_capacity(count_usize.min(4096));
    for _ in 0..count_usize {
        out.push(cur.read_str()?);
    }
    cur.finish()?;
    Ok(out)
}

fn decode_node_list(cur: &mut Cursor<'_>, depth: usize) -> Result<Vec<(String, Node)>, &'static str> {
    if depth > MAX_WIRE_DEPTH {
        return Err("cfb node tree exceeds maximum wire depth");
    }
    let count = cur.read_u32()?;
    let count_usize = usize::try_from(count).map_err(|_| "node count exceeds usize")?;
    let mut out = Vec::with_capacity(count_usize.min(4096));
    for _ in 0..count_usize {
        let tag = cur.read_u8()?;
        let name = cur.read_str()?.to_owned();
        match tag {
            1 => {
                let children = decode_node_list(cur, depth + 1)?;
                out.push((name, Node::Storage(children)));
            }
            2 => {
                let data_len = cur.read_u32()?;
                let data = cur.read_bytes(data_len)?.to_vec();
                out.push((name, Node::Stream(data)));
            }
            _ => return Err("invalid cfb node tag"),
        }
    }
    Ok(out)
}

fn decode_cfb_tree(wire: &[u8]) -> Result<Vec<(String, Node)>, &'static str> {
    let mut cur = Cursor::new(wire);
    let nodes = decode_node_list(&mut cur, 0)?;
    cur.finish()?;
    Ok(nodes)
}

// ============================================================================
// 10 C-ABI Symbols (`bc_ovba_*`, `bc_cfb_*`)
// ============================================================================

/// 1. Free a Rust-allocated `BcOvbaBuf`. No-op if `ptr == 0` or `cap == 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_ovba_buf_free(ptr: u64, len: u64, cap: u64) {
    if ptr == 0 || cap == 0 || len > cap {
        return;
    }
    let Ok(addr) = usize::try_from(ptr) else {
        return;
    };
    let Ok(len_usize) = usize::try_from(len) else {
        return;
    };
    let Ok(cap_usize) = usize::try_from(cap) else {
        return;
    };
    if addr == 0 || cap_usize > isize::MAX as usize {
        return;
    }
    // SAFETY: `(ptr, len, cap)` came from `vec_into_buf` using the global Rust allocator.
    unsafe {
        drop(Vec::from_raw_parts(addr as *mut u8, len_usize, cap_usize));
    }
}

/// 2. Copy bytes from a Rust-allocated `BcOvbaBuf` into a caller-provided destination slice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_ovba_buf_copy(
    ptr: u64,
    len: u64,
    cap: u64,
    dst_ptr: *mut u8,
    dst_len: usize,
) -> i32 {
    if len == 0 && dst_len == 0 {
        return STATUS_OK;
    }
    if ptr == 0 || len > cap || dst_ptr.is_null() || dst_len > isize::MAX as usize {
        return STATUS_BAD_INPUT;
    }
    let Ok(len_usize) = usize::try_from(len) else {
        return STATUS_BAD_INPUT;
    };
    if len_usize != dst_len {
        return STATUS_BAD_INPUT;
    }
    let Ok(addr) = usize::try_from(ptr) else {
        return STATUS_BAD_INPUT;
    };
    if addr == 0 {
        return STATUS_BAD_INPUT;
    }
    // SAFETY: `addr` points to `len_usize` valid readable bytes allocated by `vec_into_buf`;
    // `dst_ptr` points to `dst_len == len_usize` non-overlapping writable caller bytes.
    unsafe {
        std::ptr::copy_nonoverlapping(addr as *const u8, dst_ptr, dst_len);
    }
    STATUS_OK
}

/// 3. Author a deterministic `vbaProject.bin` CFB from length-prefixed source modules.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_ovba_write_project(
    mods_ptr: *const u8,
    mods_len: usize,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let wire = match unsafe { slice_from_raw(mods_ptr, mods_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let modules = match decode_modules(wire) {
        Ok(m) => m,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    match calcvba_ovba::write_project(&modules) {
        Ok(bytes) => match unsafe { vec_into_buf(bytes, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Err(WriteError::ModuleName(name)) => {
            unsafe { str_into_buf(&name, err) };
            1
        }
        Err(WriteError::Source(name)) => {
            unsafe { str_into_buf(&name, err) };
            2
        }
        Err(WriteError::Limit(what)) => {
            unsafe { str_into_buf(what, err) };
            3
        }
        Err(WriteError::Directory(e)) => {
            unsafe { str_into_buf(&e.to_string(), err) };
            4
        }
        Err(other) => {
            unsafe { str_into_buf(&other.to_string(), err) };
            4
        }
    }
}

/// 4. Compress raw bytes using MS-OVBA 2.4.1 compression.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_ovba_compress(
    in_ptr: *const u8,
    in_len: usize,
    out: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let Ok(input) = (unsafe { slice_from_raw(in_ptr, in_len) }) else {
        return STATUS_BAD_INPUT;
    };
    let compressed = calcvba_ovba::compress::compress(input);
    match unsafe { vec_into_buf(compressed, out) } {
        Ok(()) => STATUS_OK,
        Err(code) => code,
    }
}

/// 5. Decompress an MS-OVBA 2.4.1 container with output byte limit.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_ovba_decompress(
    in_ptr: *const u8,
    in_len: usize,
    limit: u64,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let input = match unsafe { slice_from_raw(in_ptr, in_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let limit_usize = usize::try_from(limit).unwrap_or(usize::MAX);
    match calcvba_ovba::compress::decompress(input, limit_usize) {
        Ok(bytes) => match unsafe { vec_into_buf(bytes, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Err(DecompressError::Invalid(what)) => {
            unsafe { str_into_buf(what, err) };
            1
        }
        Err(DecompressError::Limit) => 2,
        Err(other) => {
            unsafe { str_into_buf(&other.to_string(), err) };
            1
        }
    }
}

/// 6. Open a compound file lazily and return all non-root directory entries (never reads stream payloads).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_cfb_entries(
    data_ptr: *const u8,
    data_len: usize,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let data = match unsafe { slice_from_raw(data_ptr, data_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let compound = match Compound::open(data) {
        Ok(c) => c,
        Err(e) => {
            unsafe { str_into_buf(&e.0, err) };
            return 1;
        }
    };
    let entries = compound.entries();
    let mut buf = Vec::new();
    if let Err(msg) = push_u32(&mut buf, entries.len()) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    for entry in entries {
        let kind_tag: u8 = match entry.kind {
            EntryKind::Storage => 1,
            EntryKind::Stream => 2,
            EntryKind::Root => 3,
            _ => {
                unsafe { str_into_buf("unknown cfb entry kind", err) };
                return STATUS_BAD_INPUT;
            }
        };
        buf.push(kind_tag);
        buf.extend_from_slice(&entry.start.to_le_bytes());
        buf.extend_from_slice(&entry.size.to_le_bytes());
        if let Err(msg) = push_u32(&mut buf, entry.path.len()) {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
        buf.extend_from_slice(entry.path.as_bytes());
    }
    match unsafe { vec_into_buf(buf, out) } {
        Ok(()) => STATUS_OK,
        Err(code) => {
            unsafe { str_into_buf("output buffer conversion failed", err) };
            code
        }
    }
}

/// 7. Open a compound file and read a single stream by case-insensitive path.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_cfb_read_stream(
    data_ptr: *const u8,
    data_len: usize,
    path_ptr: *const u8,
    path_len: usize,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let data = match unsafe { slice_from_raw(data_ptr, data_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let path = match unsafe { str_from_raw(path_ptr, path_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let compound = match Compound::open(data) {
        Ok(c) => c,
        Err(e) => {
            unsafe { str_into_buf(&e.0, err) };
            return 2;
        }
    };
    match compound.read(path) {
        Ok(Some(bytes)) => match unsafe { vec_into_buf(bytes, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Ok(None) => 1,
        Err(e) => {
            unsafe { str_into_buf(&e.0, err) };
            2
        }
    }
}

/// 8. Open a compound file once and read a batch of paths with per-stream error isolation (`dc-pun36`).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_cfb_read_streams(
    data_ptr: *const u8,
    data_len: usize,
    paths_ptr: *const u8,
    paths_len: usize,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let data = match unsafe { slice_from_raw(data_ptr, data_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let paths_wire = match unsafe { slice_from_raw(paths_ptr, paths_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let paths = match decode_paths(paths_wire) {
        Ok(p) => p,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let compound = match Compound::open(data) {
        Ok(c) => c,
        Err(e) => {
            unsafe { str_into_buf(&e.0, err) };
            return 2;
        }
    };
    let mut buf = Vec::new();
    if let Err(msg) = push_u32(&mut buf, paths.len()) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    for path in paths {
        match compound.read(path) {
            Ok(None) => {
                buf.push(0u8);
                buf.extend_from_slice(&0u32.to_le_bytes());
            }
            Ok(Some(bytes)) => {
                buf.push(1u8);
                if let Err(msg) = push_u32(&mut buf, bytes.len()) {
                    unsafe { str_into_buf(msg, err) };
                    return STATUS_BAD_INPUT;
                }
                buf.extend_from_slice(&bytes);
            }
            Err(e) => {
                buf.push(2u8);
                if let Err(msg) = push_u32(&mut buf, e.0.len()) {
                    unsafe { str_into_buf(msg, err) };
                    return STATUS_BAD_INPUT;
                }
                buf.extend_from_slice(e.0.as_bytes());
            }
        }
    }
    match unsafe { vec_into_buf(buf, out) } {
        Ok(()) => STATUS_OK,
        Err(code) => {
            unsafe { str_into_buf("output buffer conversion failed", err) };
            code
        }
    }
}

/// 9. Open a compound file and extract a nested storage as a standalone v3 compound file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_cfb_extract_storage(
    data_ptr: *const u8,
    data_len: usize,
    path_ptr: *const u8,
    path_len: usize,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let data = match unsafe { slice_from_raw(data_ptr, data_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let path = match unsafe { str_from_raw(path_ptr, path_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let compound = match Compound::open(data) {
        Ok(c) => c,
        Err(e) => {
            unsafe { str_into_buf(&e.0, err) };
            return 2;
        }
    };
    match compound.extract_storage(path) {
        Ok(Some(bytes)) => match unsafe { vec_into_buf(bytes, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Ok(None) => 1,
        Err(e) => {
            unsafe { str_into_buf(&e.0, err) };
            2
        }
    }
}

/// 10. Write a recursive tree of storages and streams into a deterministic v3 compound file.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_cfb_write(
    tree_ptr: *const u8,
    tree_len: usize,
    out: *mut BcOvbaBuf,
    err: *mut BcOvbaBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let wire = match unsafe { slice_from_raw(tree_ptr, tree_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let nodes = match decode_cfb_tree(wire) {
        Ok(n) => n,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    match calcvba_ovba::cfb_write::write(nodes) {
        Some(bytes) => match unsafe { vec_into_buf(bytes, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        None => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    fn copy_and_free(buf: BcOvbaBuf) -> Vec<u8> {
        let len = usize::try_from(buf.len).unwrap();
        let mut dst = vec![0u8; len];
        let rc = unsafe { bc_ovba_buf_copy(buf.ptr, buf.len, buf.cap, dst.as_mut_ptr(), dst.len()) };
        assert_eq!(rc, STATUS_OK);
        unsafe { bc_ovba_buf_free(buf.ptr, buf.len, buf.cap) };
        dst
    }

    fn encode_single_module(kind: u8, name: &str, source: &str) -> Vec<u8> {
        let mut w = Vec::new();
        w.extend_from_slice(&1u32.to_le_bytes());
        w.push(kind);
        w.extend_from_slice(&(name.len() as u32).to_le_bytes());
        w.extend_from_slice(name.as_bytes());
        w.extend_from_slice(&(source.len() as u32).to_le_bytes());
        w.extend_from_slice(source.as_bytes());
        w
    }

    fn encode_paths_wire(paths: &[&str]) -> Vec<u8> {
        let mut w = Vec::new();
        w.extend_from_slice(&(paths.len() as u32).to_le_bytes());
        for p in paths {
            w.extend_from_slice(&(p.len() as u32).to_le_bytes());
            w.extend_from_slice(p.as_bytes());
        }
        w
    }

    #[test]
    fn null_and_zero_len_inputs_are_safe() {
        // Freeing zero/null/inconsistent descriptors is a safe no-op.
        unsafe {
            bc_ovba_buf_free(0, 0, 0);
            bc_ovba_buf_free(0, 10, 10);
            bc_ovba_buf_free(0x1000, 10, 0);
            bc_ovba_buf_free(0x1000, 20, 10);
        }

        // buf_copy handles empty (0, 0) safely even with null dst, and rejects mismatches.
        assert_eq!(
            unsafe { bc_ovba_buf_copy(0, 0, 0, ptr::null_mut(), 0) },
            STATUS_OK
        );
        assert_eq!(
            unsafe { bc_ovba_buf_copy(0, 1, 1, ptr::null_mut(), 1) },
            STATUS_BAD_INPUT
        );

        // Null out/err pointers always return STATUS_BAD_INPUT = 5.
        let mut out = BcOvbaBuf::EMPTY;
        let mut err = BcOvbaBuf::EMPTY;
        assert_eq!(
            unsafe { bc_ovba_compress(ptr::null(), 0, ptr::null_mut()) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_ovba_decompress(ptr::null(), 0, 16, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_ovba_decompress(ptr::null(), 0, 16, &mut out, ptr::null_mut()) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_ovba_write_project(ptr::null(), 0, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_cfb_entries(ptr::null(), 0, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_cfb_read_stream(ptr::null(), 0, ptr::null(), 0, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_cfb_read_streams(ptr::null(), 0, ptr::null(), 0, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe {
                bc_cfb_extract_storage(ptr::null(), 0, ptr::null(), 0, ptr::null_mut(), &mut err)
            },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_cfb_write(ptr::null(), 0, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );

        // (NULL, 0) on compress produces [0x01] without UB.
        let rc = unsafe { bc_ovba_compress(ptr::null(), 0, &mut out) };
        assert_eq!(rc, STATUS_OK);
        assert_eq!(copy_and_free(out), vec![1u8]);

        // (NULL, 1) returns STATUS_BAD_INPUT = 5 everywhere.
        assert_eq!(
            unsafe { bc_ovba_compress(ptr::null(), 1, &mut out) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe { bc_ovba_decompress(ptr::null(), 1, 16, &mut out, &mut err) },
            STATUS_BAD_INPUT
        );
        let msg = String::from_utf8(copy_and_free(err)).unwrap();
        assert!(!msg.is_empty());

        // (NULL, 0) on write_project fails wire decode (needs 4-byte count) with status 5.
        assert_eq!(
            unsafe { bc_ovba_write_project(ptr::null(), 0, &mut out, &mut err) },
            STATUS_BAD_INPUT
        );
        let _ = copy_and_free(err);
    }

    #[test]
    fn corrupt_wire_frames_and_depth_guard_return_status_5() {
        let mut out = BcOvbaBuf::EMPTY;
        let mut err = BcOvbaBuf::EMPTY;

        // Invalid module kind tag
        let bad_kind = encode_single_module(99, "Mod1", "Sub A()\nEnd Sub\n");
        assert_eq!(
            unsafe { bc_ovba_write_project(bad_kind.as_ptr(), bad_kind.len(), &mut out, &mut err) },
            STATUS_BAD_INPUT
        );
        let _ = copy_and_free(err);

        // Trailing bytes on write_project
        let mut trailing = 0u32.to_le_bytes().to_vec();
        trailing.push(0xAA);
        assert_eq!(
            unsafe { bc_ovba_write_project(trailing.as_ptr(), trailing.len(), &mut out, &mut err) },
            STATUS_BAD_INPUT
        );
        let _ = copy_and_free(err);

        // Huge hostile module count (must NOT OOM before failing EOF check)
        let huge_count = 0xFFFF_FFFFu32.to_le_bytes();
        assert_eq!(
            unsafe {
                bc_ovba_write_project(huge_count.as_ptr(), huge_count.len(), &mut out, &mut err)
            },
            STATUS_BAD_INPUT
        );
        let _ = copy_and_free(err);

        // Invalid UTF-8 path in bc_cfb_read_stream
        let bad_utf8 = [0xFFu8, 0xFEu8];
        assert_eq!(
            unsafe {
                bc_cfb_read_stream(
                    ptr::null(),
                    0,
                    bad_utf8.as_ptr(),
                    bad_utf8.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        let _ = copy_and_free(err);

        // Depth > 128 in bc_cfb_write MUST fail with STATUS_BAD_INPUT = 5
        let mut deep = Vec::new();
        for _ in 0..=MAX_WIRE_DEPTH {
            deep.extend_from_slice(&1u32.to_le_bytes()); // count = 1
            deep.push(1u8); // Storage
            deep.extend_from_slice(&1u32.to_le_bytes()); // name_len = 1
            deep.push(b'a');
        }
        deep.extend_from_slice(&0u32.to_le_bytes()); // innermost count = 0
        assert_eq!(
            unsafe { bc_cfb_write(deep.as_ptr(), deep.len(), &mut out, &mut err) },
            STATUS_BAD_INPUT
        );
        let detail = String::from_utf8(copy_and_free(err)).unwrap();
        assert!(detail.contains("depth"), "unexpected detail: {detail}");
    }

    #[test]
    fn all_ten_symbols_round_trip_cleanly() {
        let mut out = BcOvbaBuf::EMPTY;
        let mut err = BcOvbaBuf::EMPTY;

        // 1. write_project (0 modules -> valid empty VBAProject)
        let empty_mods = 0u32.to_le_bytes();
        assert_eq!(
            unsafe {
                bc_ovba_write_project(empty_mods.as_ptr(), empty_mods.len(), &mut out, &mut err)
            },
            STATUS_OK
        );
        let empty_proj = copy_and_free(out);
        assert!(calcvba_ovba::cfb::is_compound(&empty_proj));

        // 2. write_project (1 standard module) + error cases
        let mod_wire = encode_single_module(0, "Module1", "Sub Hello()\nEnd Sub\n");
        assert_eq!(
            unsafe { bc_ovba_write_project(mod_wire.as_ptr(), mod_wire.len(), &mut out, &mut err) },
            STATUS_OK
        );
        let proj = copy_and_free(out);

        let bad_name = encode_single_module(0, "1Bad", "Sub X()\nEnd Sub\n");
        assert_eq!(
            unsafe { bc_ovba_write_project(bad_name.as_ptr(), bad_name.len(), &mut out, &mut err) },
            1
        );
        assert_eq!(String::from_utf8(copy_and_free(err)).unwrap(), "1Bad");

        let bad_src = encode_single_module(0, "Module1", "' \0nul");
        assert_eq!(
            unsafe { bc_ovba_write_project(bad_src.as_ptr(), bad_src.len(), &mut out, &mut err) },
            2
        );
        assert_eq!(String::from_utf8(copy_and_free(err)).unwrap(), "Module1");

        // 3. compress + decompress + decompress error
        let raw = b"Attribute VB_Name = \"Module1\"\r\nSub Hello()\r\nEnd Sub\r\n";
        assert_eq!(
            unsafe { bc_ovba_compress(raw.as_ptr(), raw.len(), &mut out) },
            STATUS_OK
        );
        let packed = copy_and_free(out);

        assert_eq!(
            unsafe {
                bc_ovba_decompress(packed.as_ptr(), packed.len(), raw.len() as u64, &mut out, &mut err)
            },
            STATUS_OK
        );
        assert_eq!(copy_and_free(out), raw);

        assert_eq!(
            unsafe { bc_ovba_decompress(packed.as_ptr(), packed.len(), 4, &mut out, &mut err) },
            2 // Limit
        );
        assert_eq!(
            unsafe { bc_ovba_decompress(b"\x02".as_ptr(), 1, 16, &mut out, &mut err) },
            1 // Invalid("signature")
        );
        assert_eq!(String::from_utf8(copy_and_free(err)).unwrap(), "signature");

        // 4. cfb_entries + cfb_read_stream + cfb_read_streams + cfb_extract_storage
        assert_eq!(
            unsafe { bc_cfb_entries(proj.as_ptr(), proj.len(), &mut out, &mut err) },
            STATUS_OK
        );
        let entries_wire = copy_and_free(out);
        assert!(entries_wire.len() > 4);

        let path = "VBA/Module1";
        assert_eq!(
            unsafe {
                bc_cfb_read_stream(
                    proj.as_ptr(),
                    proj.len(),
                    path.as_ptr(),
                    path.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_OK
        );
        let mod_stream = copy_and_free(out);
        assert!(!mod_stream.is_empty());

        let missing = "NO/SUCH";
        assert_eq!(
            unsafe {
                bc_cfb_read_stream(
                    proj.as_ptr(),
                    proj.len(),
                    missing.as_ptr(),
                    missing.len(),
                    &mut out,
                    &mut err,
                )
            },
            1 // None
        );

        let paths = encode_paths_wire(&["PROJECT", "NO/SUCH", "VBA/Module1"]);
        assert_eq!(
            unsafe {
                bc_cfb_read_streams(
                    proj.as_ptr(),
                    proj.len(),
                    paths.as_ptr(),
                    paths.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_OK
        );
        let batch = copy_and_free(out);
        assert_eq!(u32::from_le_bytes(batch[0..4].try_into().unwrap()), 3);

        let storage_path = "VBA";
        assert_eq!(
            unsafe {
                bc_cfb_extract_storage(
                    proj.as_ptr(),
                    proj.len(),
                    storage_path.as_ptr(),
                    storage_path.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_OK
        );
        let extracted = copy_and_free(out);
        assert!(calcvba_ovba::cfb::is_compound(&extracted));

        // 5. cfb_write
        let mut tree = Vec::new();
        tree.extend_from_slice(&1u32.to_le_bytes()); // 1 root child
        tree.push(2u8); // Stream
        tree.extend_from_slice(&4u32.to_le_bytes());
        tree.extend_from_slice(b"Book");
        tree.extend_from_slice(&3u32.to_le_bytes());
        tree.extend_from_slice(&[1, 2, 3]);
        assert_eq!(
            unsafe { bc_cfb_write(tree.as_ptr(), tree.len(), &mut out, &mut err) },
            STATUS_OK
        );
        let written = copy_and_free(out);
        assert!(calcvba_ovba::cfb::is_compound(&written));
    }
}
