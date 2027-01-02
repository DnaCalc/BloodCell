//! Isolated C-ABI staticlib bridge wrapping `calcforms-designer` & `calcforms-formfile`
//! (`DnaCalc/CalcForms.git` @ `1a38c09e`) for BloodCell's `pkg/calc_forms_bridge`.
//!
//! Exposes 8 stateless C-ABI symbols (`bc_forms_{buf_free,buf_copy,blank,open,apply,set_header,
//! describe_form,describe_control}`). Because release builds use `panic = "abort"`, every pointer,
//! length, UTF-8 slice, JSON command, and recursion depth (`MAX_WIRE_DEPTH = 128`) is strictly
//! validated before calling into `calcforms-*`.

use calcforms_formfile::{ControlKind, Folder, FormFile, Node, Tab};
use serde_json::Value;
use std::mem::ManuallyDrop;

const STATUS_OK: i32 = 0;
const STATUS_FORMS_ERROR: i32 = 1;
const STATUS_NOT_FOUND: i32 = 2;
const STATUS_BAD_INPUT: i32 = 5;

const MAX_WIRE_DEPTH: usize = 128;
const NOT_TAB_MSG: &str = "expected a TabStrip or MultiPage";

/// Fixed-width `u64` buffer descriptor matching Blood's `@repr(C) @derive(Copy) struct BcFormsBuf`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BcFormsBuf {
    pub ptr: u64,
    pub len: u64,
    pub cap: u64,
}

impl BcFormsBuf {
    const EMPTY: Self = Self {
        ptr: 0,
        len: 0,
        cap: 0,
    };
}

unsafe fn init_out(out: *mut BcFormsBuf) -> Result<(), i32> {
    if out.is_null() {
        return Err(STATUS_BAD_INPUT);
    }
    // SAFETY: caller contract guarantees non-null valid writable pointer to BcFormsBuf.
    unsafe {
        *out = BcFormsBuf::EMPTY;
    }
    Ok(())
}

unsafe fn vec_into_buf(v: Vec<u8>, out: *mut BcFormsBuf) -> Result<(), i32> {
    if v.is_empty() || v.capacity() == 0 {
        // SAFETY: `out` was already checked non-null by `init_out`.
        unsafe {
            *out = BcFormsBuf::EMPTY;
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
        *out = BcFormsBuf { ptr, len, cap };
    }
    Ok(())
}

unsafe fn str_into_buf(s: &str, out: *mut BcFormsBuf) {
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

fn push_u32(buf: &mut Vec<u8>, val: usize) -> Result<(), &'static str> {
    let v = u32::try_from(val).map_err(|_| "wire length exceeds u32")?;
    buf.extend_from_slice(&v.to_le_bytes());
    Ok(())
}

fn push_str(buf: &mut Vec<u8>, s: &str) -> Result<(), &'static str> {
    push_u32(buf, s.len())?;
    buf.extend_from_slice(s.as_bytes());
    Ok(())
}

fn push_opt_str(buf: &mut Vec<u8>, s: Option<&str>) -> Result<(), &'static str> {
    match s {
        None => {
            buf.push(0u8);
            Ok(())
        }
        Some(text) => {
            buf.push(1u8);
            push_str(buf, text)
        }
    }
}

fn push_bytes(buf: &mut Vec<u8>, data: &[u8]) -> Result<(), &'static str> {
    push_u32(buf, data.len())?;
    buf.extend_from_slice(data);
    Ok(())
}

fn check_json_depth(v: &Value, depth: usize) -> Result<(), &'static str> {
    if depth > MAX_WIRE_DEPTH {
        return Err("command JSON exceeds maximum wire depth");
    }
    match v {
        Value::Array(items) => {
            for item in items {
                check_json_depth(item, depth + 1)?;
            }
        }
        Value::Object(map) => {
            for item in map.values() {
                check_json_depth(item, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn encode_control_kind(kind: ControlKind) -> u8 {
    match kind {
        ControlKind::Label => 0,
        ControlKind::CommandButton => 1,
        ControlKind::TextBox => 2,
        ControlKind::CheckBox => 3,
        ControlKind::OptionButton => 4,
        ControlKind::ToggleButton => 5,
        ControlKind::ListBox => 6,
        ControlKind::ComboBox => 7,
        ControlKind::Frame => 8,
        ControlKind::MultiPage => 9,
        ControlKind::TabStrip => 10,
        ControlKind::ScrollBar => 11,
        ControlKind::SpinButton => 12,
        ControlKind::Image => 13,
        ControlKind::RefEdit => 14,
    }
}

fn encode_tab(buf: &mut Vec<u8>, tab: &Tab) -> Result<(), &'static str> {
    push_str(buf, &tab.name)?;
    push_str(buf, &tab.caption)?;
    push_str(buf, &tab.tip)?;
    push_str(buf, &tab.tag)?;
    push_str(buf, &tab.accelerator)?;
    buf.push(u8::from(tab.visible));
    buf.push(u8::from(tab.enabled));
    Ok(())
}

fn encode_folder(buf: &mut Vec<u8>, folder: &Folder, depth: usize) -> Result<(), &'static str> {
    if depth > MAX_WIRE_DEPTH {
        return Err("form folder tree exceeds maximum wire depth");
    }
    push_str(buf, &folder.storage_name)?;
    match folder.form.record.size(10) {
        Ok((w, h)) => {
            buf.push(0u8);
            buf.extend_from_slice(&w.to_bits().to_le_bytes());
            buf.extend_from_slice(&h.to_bits().to_le_bytes());
        }
        Err(msg) => {
            buf.push(1u8);
            push_str(buf, &msg)?;
        }
    }
    push_u32(buf, folder.children.len())?;
    for node in &folder.children {
        encode_node(buf, node, depth + 1)?;
    }
    Ok(())
}

fn encode_node(buf: &mut Vec<u8>, node: &Node, depth: usize) -> Result<(), &'static str> {
    if depth > MAX_WIRE_DEPTH {
        return Err("form node tree exceeds maximum wire depth");
    }
    buf.extend_from_slice(&node.id().to_le_bytes());
    push_str(buf, &node.name())?;
    buf.extend_from_slice(&node.class().to_le_bytes());
    match node.kind() {
        None => buf.push(255u8),
        Some(k) => buf.push(encode_control_kind(k)),
    }
    match node.nested.as_deref() {
        None => buf.push(0u8),
        Some(sub) => {
            buf.push(1u8);
            encode_folder(buf, sub, depth + 1)?;
        }
    }
    match node.tab_items() {
        Ok(items) => {
            buf.push(0u8);
            push_u32(buf, items.len())?;
            for (name, caption) in &items {
                push_str(buf, name)?;
                push_str(buf, caption)?;
            }
        }
        Err(msg) if msg == NOT_TAB_MSG => {
            buf.push(2u8);
        }
        Err(msg) => {
            buf.push(1u8);
            push_str(buf, &msg)?;
        }
    }
    match node.tabs() {
        Ok(tabs) => {
            buf.push(0u8);
            push_u32(buf, tabs.len())?;
            for tab in &tabs {
                encode_tab(buf, tab)?;
            }
        }
        Err(msg) if msg == NOT_TAB_MSG => {
            buf.push(2u8);
        }
        Err(msg) => {
            buf.push(1u8);
            push_str(buf, &msg)?;
        }
    }
    Ok(())
}

fn encode_form_encoded(file: &FormFile) -> Result<Vec<u8>, (i32, String)> {
    let (frm_bytes, frx) = file.encode().map_err(|e| (STATUS_FORMS_ERROR, e))?;
    let frm_text = file.header.text();
    let mut buf = Vec::with_capacity(frm_text.len() + frm_bytes.len() + frx.len() + 256);
    push_str(&mut buf, &frm_text).map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    push_bytes(&mut buf, &frm_bytes).map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    push_bytes(&mut buf, &frx).map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    push_str(&mut buf, &file.header.name).map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    push_opt_str(&mut buf, file.header.get("ClientLeft"))
        .map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    push_opt_str(&mut buf, file.header.get("ClientTop"))
        .map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    for v in file.rect {
        buf.extend_from_slice(&v.to_le_bytes());
    }
    encode_folder(&mut buf, &file.root, 0).map_err(|e| (STATUS_BAD_INPUT, e.to_owned()))?;
    Ok(buf)
}

fn node_by_id(folder: &Folder, id: u32) -> Option<&Node> {
    if let Some(own) = folder.children.iter().find(|n| n.id() == id) {
        return Some(own);
    }
    folder
        .children
        .iter()
        .find_map(|n| n.nested.as_deref().and_then(|sub| node_by_id(sub, id)))
}

// ============================================================================
// 8 C-ABI Symbols (`bc_forms_*`)
// ============================================================================

/// 1. Free a Rust-allocated `BcFormsBuf`. No-op if `ptr == 0` or `cap == 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_buf_free(ptr: u64, len: u64, cap: u64) {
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

/// 2. Copy bytes from a Rust-allocated `BcFormsBuf` into a caller-provided destination slice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_buf_copy(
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

/// 3. Create a blank UserForm (`calcforms_designer::blank`), encode, and snapshot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_blank(
    name_ptr: *const u8,
    name_len: usize,
    width: f64,
    height: f64,
    out: *mut BcFormsBuf,
    err: *mut BcFormsBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let name = match unsafe { str_from_raw(name_ptr, name_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let file = match calcforms_designer::blank(name, width, height) {
        Ok(f) => f,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    match encode_form_encoded(&file) {
        Ok(wire) => match unsafe { vec_into_buf(wire, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Err((code, msg)) => {
            unsafe { str_into_buf(&msg, err) };
            code
        }
    }
}

/// 4. Open an existing `(frm, frx)` UserForm (`FormFile::open`), encode, and snapshot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_open(
    frm_ptr: *const u8,
    frm_len: usize,
    frx_ptr: *const u8,
    frx_len: usize,
    project: u8,
    out: *mut BcFormsBuf,
    err: *mut BcFormsBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if project > 1 {
        unsafe { str_into_buf("invalid project flag", err) };
        return STATUS_BAD_INPUT;
    }
    let frm = match unsafe { slice_from_raw(frm_ptr, frm_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let frx = match unsafe { slice_from_raw(frx_ptr, frx_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let file = match FormFile::open(frm, frx, project == 1) {
        Ok(f) => f,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    match encode_form_encoded(&file) {
        Ok(wire) => match unsafe { vec_into_buf(wire, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Err((code, msg)) => {
            unsafe { str_into_buf(&msg, err) };
            code
        }
    }
}

/// 5. Open `(frm, frx)`, apply designer JSON command (`calcforms_designer::apply`), encode, and snapshot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_apply(
    frm_ptr: *const u8,
    frm_len: usize,
    frx_ptr: *const u8,
    frx_len: usize,
    project: u8,
    cmd_ptr: *const u8,
    cmd_len: usize,
    out: *mut BcFormsBuf,
    err: *mut BcFormsBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if project > 1 {
        unsafe { str_into_buf("invalid project flag", err) };
        return STATUS_BAD_INPUT;
    }
    let frm = match unsafe { slice_from_raw(frm_ptr, frm_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let frx = match unsafe { slice_from_raw(frx_ptr, frx_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let cmd_str = match unsafe { str_from_raw(cmd_ptr, cmd_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let cmd: Value = match serde_json::from_str(cmd_str) {
        Ok(v) => v,
        Err(e) => {
            unsafe { str_into_buf(&format!("invalid command JSON: {e}"), err) };
            return STATUS_BAD_INPUT;
        }
    };
    if let Err(msg) = check_json_depth(&cmd, 0) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    let mut file = match FormFile::open(frm, frx, project == 1) {
        Ok(f) => f,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    if let Err(e) = calcforms_designer::apply(&mut file, &cmd) {
        unsafe { str_into_buf(&e, err) };
        return STATUS_FORMS_ERROR;
    }
    match encode_form_encoded(&file) {
        Ok(wire) => match unsafe { vec_into_buf(wire, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Err((code, msg)) => {
            unsafe { str_into_buf(&msg, err) };
            code
        }
    }
}

/// 6. Open `(frm, frx)`, update a header key (`file.header.set(key, value)`), encode, and snapshot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_set_header(
    frm_ptr: *const u8,
    frm_len: usize,
    frx_ptr: *const u8,
    frx_len: usize,
    project: u8,
    key_ptr: *const u8,
    key_len: usize,
    val_ptr: *const u8,
    val_len: usize,
    out: *mut BcFormsBuf,
    err: *mut BcFormsBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if project > 1 {
        unsafe { str_into_buf("invalid project flag", err) };
        return STATUS_BAD_INPUT;
    }
    let frm = match unsafe { slice_from_raw(frm_ptr, frm_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let frx = match unsafe { slice_from_raw(frx_ptr, frx_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let key = match unsafe { str_from_raw(key_ptr, key_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let val = match unsafe { str_from_raw(val_ptr, val_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let mut file = match FormFile::open(frm, frx, project == 1) {
        Ok(f) => f,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    if let Err(e) = file.header.set(key, val) {
        unsafe { str_into_buf(&e, err) };
        return STATUS_FORMS_ERROR;
    }
    match encode_form_encoded(&file) {
        Ok(wire) => match unsafe { vec_into_buf(wire, out) } {
            Ok(()) => STATUS_OK,
            Err(code) => {
                unsafe { str_into_buf("output buffer conversion failed", err) };
                code
            }
        },
        Err((code, msg)) => {
            unsafe { str_into_buf(&msg, err) };
            code
        }
    }
}

/// 7. Open `(frm, frx)` and return `calcforms_designer::form(&file)` serialized as UTF-8 JSON.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_describe_form(
    frm_ptr: *const u8,
    frm_len: usize,
    frx_ptr: *const u8,
    frx_len: usize,
    project: u8,
    out: *mut BcFormsBuf,
    err: *mut BcFormsBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if project > 1 {
        unsafe { str_into_buf("invalid project flag", err) };
        return STATUS_BAD_INPUT;
    }
    let frm = match unsafe { slice_from_raw(frm_ptr, frm_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let frx = match unsafe { slice_from_raw(frx_ptr, frx_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let file = match FormFile::open(frm, frx, project == 1) {
        Ok(f) => f,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    let described = match calcforms_designer::form(&file) {
        Ok(v) => v,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    let json_text = match serde_json::to_string(&described) {
        Ok(s) => s,
        Err(e) => {
            unsafe { str_into_buf(&e.to_string(), err) };
            return STATUS_FORMS_ERROR;
        }
    };
    match unsafe { vec_into_buf(json_text.into_bytes(), out) } {
        Ok(()) => STATUS_OK,
        Err(code) => {
            unsafe { str_into_buf("output buffer conversion failed", err) };
            code
        }
    }
}

/// 8. Open `(frm, frx)`, find `node_id`, and return `calcforms_designer::control(node)` as UTF-8 JSON.
///    Returns `STATUS_NOT_FOUND` (2) if `node_id` is absent.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_forms_describe_control(
    frm_ptr: *const u8,
    frm_len: usize,
    frx_ptr: *const u8,
    frx_len: usize,
    project: u8,
    node_id: u32,
    out: *mut BcFormsBuf,
    err: *mut BcFormsBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if project > 1 {
        unsafe { str_into_buf("invalid project flag", err) };
        return STATUS_BAD_INPUT;
    }
    let frm = match unsafe { slice_from_raw(frm_ptr, frm_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let frx = match unsafe { slice_from_raw(frx_ptr, frx_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let file = match FormFile::open(frm, frx, project == 1) {
        Ok(f) => f,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    let Some(node) = node_by_id(&file.root, node_id) else {
        return STATUS_NOT_FOUND;
    };
    let described = match calcforms_designer::control(node) {
        Ok(v) => v,
        Err(e) => {
            unsafe { str_into_buf(&e, err) };
            return STATUS_FORMS_ERROR;
        }
    };
    let json_text = match serde_json::to_string(&described) {
        Ok(s) => s,
        Err(e) => {
            unsafe { str_into_buf(&e.to_string(), err) };
            return STATUS_FORMS_ERROR;
        }
    };
    match unsafe { vec_into_buf(json_text.into_bytes(), out) } {
        Ok(()) => STATUS_OK,
        Err(code) => {
            unsafe { str_into_buf("output buffer conversion failed", err) };
            code
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    fn copy_and_free(buf: BcFormsBuf) -> Vec<u8> {
        let len = usize::try_from(buf.len).unwrap();
        let mut dst = vec![0u8; len];
        let rc =
            unsafe { bc_forms_buf_copy(buf.ptr, buf.len, buf.cap, dst.as_mut_ptr(), dst.len()) };
        assert_eq!(rc, STATUS_OK);
        unsafe { bc_forms_buf_free(buf.ptr, buf.len, buf.cap) };
        dst
    }

    fn unpack_frm_frx(wire: &[u8]) -> (String, Vec<u8>, Vec<u8>) {
        let mut at = 0usize;
        let take_u32 = |at: &mut usize| -> usize {
            let v = u32::from_le_bytes(wire[*at..*at + 4].try_into().unwrap()) as usize;
            *at += 4;
            v
        };
        let tlen = take_u32(&mut at);
        let frm_text = std::str::from_utf8(&wire[at..at + tlen]).unwrap().to_owned();
        at += tlen;
        let blen = take_u32(&mut at);
        let frm_bytes = wire[at..at + blen].to_vec();
        at += blen;
        let flen = take_u32(&mut at);
        let frx = wire[at..at + flen].to_vec();
        (frm_text, frm_bytes, frx)
    }

    fn apply_cmd(frm: &[u8], frx: &[u8], cmd: &str) -> (String, Vec<u8>, Vec<u8>, Vec<u8>) {
        let mut out = BcFormsBuf::EMPTY;
        let mut err = BcFormsBuf::EMPTY;
        let rc = unsafe {
            bc_forms_apply(
                frm.as_ptr(),
                frm.len(),
                frx.as_ptr(),
                frx.len(),
                1,
                cmd.as_ptr(),
                cmd.len(),
                &mut out,
                &mut err,
            )
        };
        let err_bytes = copy_and_free(err);
        assert_eq!(
            rc,
            STATUS_OK,
            "apply failed for {cmd}: {}",
            String::from_utf8_lossy(&err_bytes)
        );
        let wire = copy_and_free(out);
        let (ft, fb, fx) = unpack_frm_frx(&wire);
        (ft, fb, fx, wire)
    }

    #[test]
    fn null_zero_invalid_json_and_depth_128_refusals() {
        unsafe {
            bc_forms_buf_free(0, 0, 0);
            bc_forms_buf_free(0, 10, 10);
            bc_forms_buf_free(0x1000, 10, 0);
            bc_forms_buf_free(0x1000, 20, 10);
        }
        assert_eq!(
            unsafe { bc_forms_buf_copy(0, 0, 0, ptr::null_mut(), 0) },
            STATUS_OK
        );
        assert_eq!(
            unsafe { bc_forms_buf_copy(0, 1, 1, ptr::null_mut(), 1) },
            STATUS_BAD_INPUT
        );

        let mut out = BcFormsBuf::EMPTY;
        let mut err = BcFormsBuf::EMPTY;

        // Null out/err pointers
        assert_eq!(
            unsafe { bc_forms_blank(ptr::null(), 0, 240.0, 180.0, ptr::null_mut(), &mut err) },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe {
                bc_forms_open(
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    0,
                    &mut out,
                    ptr::null_mut(),
                )
            },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe {
                bc_forms_apply(
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    2,
                    ptr::null(),
                    0,
                    &mut out,
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        assert!(!copy_and_free(err).is_empty());

        // Invalid JSON command returns STATUS_BAD_INPUT (5)
        let bad_json = "{not json";
        assert_eq!(
            unsafe {
                bc_forms_apply(
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    0,
                    bad_json.as_ptr(),
                    bad_json.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        assert!(String::from_utf8(copy_and_free(err))
            .unwrap()
            .contains("invalid command JSON"));

        // JSON nested past depth 128 returns STATUS_BAD_INPUT (5)
        let mut deep_json = String::new();
        for _ in 0..135 {
            deep_json.push('[');
        }
        for _ in 0..135 {
            deep_json.push(']');
        }
        assert_eq!(
            unsafe {
                bc_forms_apply(
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    0,
                    deep_json.as_ptr(),
                    deep_json.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        assert!(!copy_and_free(err).is_empty());
    }

    #[test]
    fn blank_all_11_ops_set_header_open_and_describe_round_trip() {
        let mut out = BcFormsBuf::EMPTY;
        let mut err = BcFormsBuf::EMPTY;
        let name = "UserForm1";
        let rc = unsafe {
            bc_forms_blank(
                name.as_ptr(),
                name.len(),
                240.0,
                180.0,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_OK);
        let _ = copy_and_free(err);
        let wire = copy_and_free(out);
        let (mut frm_text, _, mut frx) = unpack_frm_frx(&wire);

        // 1. add (CommandButton, Label, MultiPage)
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"add","kind":"CommandButton","name":"OkBtn","left":10,"top":10,"width":60,"height":24}"#,
        );
        frm_text = ft;
        frx = fx;

        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"add","kind":"Label","name":"TitleLbl","left":10,"top":40,"width":80,"height":18}"#,
        );
        frm_text = ft;
        frx = fx;

        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"add","kind":"MultiPage","name":"Tabs1","left":10,"top":65,"width":200,"height":90}"#,
        );
        frm_text = ft;
        frx = fx;

        // 2. rename
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"rename","name":"TitleLbl","new":"HeaderLbl"}"#,
        );
        frm_text = ft;
        frx = fx;

        // 3. move
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"move","name":"OkBtn","left":15,"top":12}"#,
        );
        frm_text = ft;
        frx = fx;

        // 4. resize
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"resize","name":"OkBtn","width":72,"height":26}"#,
        );
        frm_text = ft;
        frx = fx;

        // 5. order
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"order","name":"OkBtn","direction":"front"}"#,
        );
        frm_text = ft;
        frx = fx;

        // 6. set
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"set","name":"OkBtn","property":"Caption","value":"Accept"}"#,
        );
        frm_text = ft;
        frx = fx;

        // 7. add_page
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"add_page","name":"Tabs1","caption":"Summary"}"#,
        );
        frm_text = ft;
        frx = fx;

        // 8. set_page
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"set_page","name":"Tabs1","index":2,"property":"Caption","value":"Overview"}"#,
        );
        frm_text = ft;
        frx = fx;

        // 9. move_page
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"move_page","name":"Tabs1","index":2,"to":0}"#,
        );
        frm_text = ft;
        frx = fx;

        // 10. delete_page
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"delete_page","name":"Tabs1","index":2}"#,
        );
        frm_text = ft;
        frx = fx;

        // 11. delete
        let (ft, _, fx, _) = apply_cmd(
            frm_text.as_bytes(),
            &frx,
            r#"{"op":"delete","name":"HeaderLbl"}"#,
        );
        frm_text = ft;
        frx = fx;

        // set_header (ClientLeft)
        let key = "ClientLeft";
        let val = "320";
        let rc = unsafe {
            bc_forms_set_header(
                frm_text.as_bytes().as_ptr(),
                frm_text.len(),
                frx.as_ptr(),
                frx.len(),
                1,
                key.as_ptr(),
                key.len(),
                val.as_ptr(),
                val.len(),
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_OK);
        let _ = copy_and_free(err);
        let (frm_text, _, frx) = unpack_frm_frx(&copy_and_free(out));
        assert!(frm_text.contains("320"));

        // open round-trip
        let rc = unsafe {
            bc_forms_open(
                frm_text.as_bytes().as_ptr(),
                frm_text.len(),
                frx.as_ptr(),
                frx.len(),
                1,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_OK);
        let _ = copy_and_free(err);
        let _ = copy_and_free(out);

        // describe_form
        let rc = unsafe {
            bc_forms_describe_form(
                frm_text.as_bytes().as_ptr(),
                frm_text.len(),
                frx.as_ptr(),
                frx.len(),
                1,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_OK);
        let _ = copy_and_free(err);
        let form_json: Value = serde_json::from_slice(&copy_and_free(out)).unwrap();
        assert_eq!(form_json["Name"], "UserForm1");

        // describe_control present (OkBtn id = 1) & missing (9999 -> STATUS_NOT_FOUND = 2)
        let file = FormFile::open(frm_text.as_bytes(), &frx, true).unwrap();
        let ok_id = file
            .root
            .children
            .iter()
            .find(|n| n.name() == "OkBtn")
            .unwrap()
            .id();
        let rc = unsafe {
            bc_forms_describe_control(
                frm_text.as_bytes().as_ptr(),
                frm_text.len(),
                frx.as_ptr(),
                frx.len(),
                1,
                ok_id,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_OK);
        let _ = copy_and_free(err);
        let ctrl_json: Value = serde_json::from_slice(&copy_and_free(out)).unwrap();
        assert_eq!(ctrl_json["Caption"], "Accept");

        let rc = unsafe {
            bc_forms_describe_control(
                frm_text.as_bytes().as_ptr(),
                frm_text.len(),
                frx.as_ptr(),
                frx.len(),
                1,
                9999,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_NOT_FOUND);
        let _ = copy_and_free(out);
        let _ = copy_and_free(err);
    }
}
