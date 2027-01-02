//! Isolated C-ABI staticlib bridge wrapping `calcvba-office` (`DnaCalc/CalcVBA.git` @ `8f658e99`,
//! `default-features = false`) for BloodCell's `pkg/calc_vba_office_bridge`.
//!
//! Exposes 5 stateless C-ABI symbols (`bc_vba_office_{buf_free,buf_copy,read_bin,apply_ops,form_files}`).
//! Because release builds use `panic = "abort"`, every pointer, length, UTF-8 slice, wire frame,
//! and depth/size bound is strictly validated before calling into `calcvba-office`.

use calcvba_office::{
    Error, Module, ModuleKind, Project, ProjectProperties, ReadLimits, Reference, ReferenceKind,
};
use std::mem::ManuallyDrop;

const STATUS_OK: i32 = 0;
const STATUS_IO: i32 = 1;
const STATUS_INVALID: i32 = 2;
const STATUS_LIMIT: i32 = 3;
const STATUS_CODEPAGE: i32 = 4;
const STATUS_BAD_INPUT: i32 = 5;
const STATUS_ENCODING: i32 = 6;
const STATUS_NO_PROJECT: i32 = 7;
const STATUS_LOCKED: i32 = 8;
const STATUS_UNSUPPORTED: i32 = 9;

const MAX_WIRE_DEPTH: usize = 128;

/// Fixed-width `u64` buffer descriptor matching Blood's `@repr(C) @derive(Copy) struct BcVbaOfficeBuf`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BcVbaOfficeBuf {
    pub ptr: u64,
    pub len: u64,
    pub cap: u64,
}

impl BcVbaOfficeBuf {
    const EMPTY: Self = Self {
        ptr: 0,
        len: 0,
        cap: 0,
    };
}

unsafe fn init_out(out: *mut BcVbaOfficeBuf) -> Result<(), i32> {
    if out.is_null() {
        return Err(STATUS_BAD_INPUT);
    }
    // SAFETY: caller contract guarantees non-null valid writable pointer to BcVbaOfficeBuf.
    unsafe {
        *out = BcVbaOfficeBuf::EMPTY;
    }
    Ok(())
}

unsafe fn vec_into_buf(v: Vec<u8>, out: *mut BcVbaOfficeBuf) -> Result<(), i32> {
    if v.is_empty() || v.capacity() == 0 {
        // SAFETY: `out` was already checked non-null by `init_out`.
        unsafe {
            *out = BcVbaOfficeBuf::EMPTY;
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
        *out = BcVbaOfficeBuf { ptr, len, cap };
    }
    Ok(())
}

unsafe fn str_into_buf(s: &str, out: *mut BcVbaOfficeBuf) {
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

unsafe fn map_office_error(e: Error, err: *mut BcVbaOfficeBuf) -> i32 {
    match e {
        Error::Io(io_err) => {
            unsafe { str_into_buf(&io_err.to_string(), err) };
            STATUS_IO
        }
        Error::Invalid(msg) => {
            unsafe { str_into_buf(&msg, err) };
            STATUS_INVALID
        }
        Error::Limit(what) => {
            unsafe { str_into_buf(what, err) };
            STATUS_LIMIT
        }
        Error::Codepage(cp) => {
            unsafe { str_into_buf(&cp.to_string(), err) };
            STATUS_CODEPAGE
        }
        Error::Encoding(cp) => {
            unsafe { str_into_buf(&cp.to_string(), err) };
            STATUS_ENCODING
        }
        Error::NoProject => STATUS_NO_PROJECT,
        Error::Locked => STATUS_LOCKED,
        Error::Unsupported(msg) => {
            unsafe { str_into_buf(&msg, err) };
            STATUS_UNSUPPORTED
        }
    }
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

    fn read_u16(&mut self) -> Result<u16, &'static str> {
        let end = self.at.checked_add(2).ok_or("wire offset overflow")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated wire u16")?;
        self.at = end;
        Ok(u16::from_le_bytes([slice[0], slice[1]]))
    }

    fn read_u32(&mut self) -> Result<u32, &'static str> {
        let end = self.at.checked_add(4).ok_or("wire offset overflow")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated wire u32")?;
        self.at = end;
        Ok(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
    }

    fn read_u64(&mut self) -> Result<u64, &'static str> {
        let end = self.at.checked_add(8).ok_or("wire offset overflow")?;
        let slice = self.bytes.get(self.at..end).ok_or("truncated wire u64")?;
        self.at = end;
        Ok(u64::from_le_bytes([
            slice[0], slice[1], slice[2], slice[3], slice[4], slice[5], slice[6], slice[7],
        ]))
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

    fn read_opt_str(&mut self) -> Result<Option<String>, &'static str> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.read_str()?.to_owned())),
            _ => Err("invalid Option<str> tag"),
        }
    }

    fn read_opt_u32(&mut self) -> Result<Option<u32>, &'static str> {
        match self.read_u8()? {
            0 => Ok(None),
            1 => Ok(Some(self.read_u32()?)),
            _ => Err("invalid Option<u32> tag"),
        }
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

fn push_opt_u32(buf: &mut Vec<u8>, v: Option<u32>) {
    match v {
        None => buf.push(0u8),
        Some(val) => {
            buf.push(1u8);
            buf.extend_from_slice(&val.to_le_bytes());
        }
    }
}

fn decode_limits(wire: &[u8]) -> Result<ReadLimits, &'static str> {
    if wire.len() != 48 {
        return Err("limits wire frame must be 48 bytes");
    }
    let mut cur = Cursor::new(wire);
    let workbook_bytes = usize::try_from(cur.read_u64()?).unwrap_or(usize::MAX);
    let project_bytes = usize::try_from(cur.read_u64()?).unwrap_or(usize::MAX);
    let directory_bytes = usize::try_from(cur.read_u64()?).unwrap_or(usize::MAX);
    let modules = usize::try_from(cur.read_u64()?).unwrap_or(usize::MAX);
    let module_bytes = usize::try_from(cur.read_u64()?).unwrap_or(usize::MAX);
    let total_source_bytes = usize::try_from(cur.read_u64()?).unwrap_or(usize::MAX);
    cur.finish()?;
    Ok(ReadLimits {
        workbook_bytes,
        project_bytes,
        directory_bytes,
        modules,
        module_bytes,
        total_source_bytes,
    })
}

fn decode_module_kind(tag: u8) -> Result<ModuleKind, &'static str> {
    match tag {
        0 => Ok(ModuleKind::Standard),
        1 => Ok(ModuleKind::Class),
        2 => Ok(ModuleKind::Document),
        3 => Ok(ModuleKind::Form),
        _ => Err("invalid module kind tag"),
    }
}

fn encode_module_kind(kind: ModuleKind) -> u8 {
    match kind {
        ModuleKind::Standard => 0,
        ModuleKind::Class => 1,
        ModuleKind::Document => 2,
        ModuleKind::Form => 3,
    }
}

fn decode_reference(cur: &mut Cursor<'_>) -> Result<Reference, &'static str> {
    let name = cur.read_str()?.to_owned();
    let kind_tag = cur.read_u8()?;
    let kind = match kind_tag {
        0 => {
            let libid = cur.read_str()?.to_owned();
            ReferenceKind::Registered { libid }
        }
        1 => {
            let absolute = cur.read_str()?.to_owned();
            let relative = cur.read_str()?.to_owned();
            let major = cur.read_u32()?;
            let minor = cur.read_u16()?;
            ReferenceKind::Project {
                absolute,
                relative,
                major,
                minor,
            }
        }
        2 => {
            let original = cur.read_opt_str()?;
            let twiddled = cur.read_str()?.to_owned();
            let extended_name = cur.read_opt_str()?;
            let extended = cur.read_str()?.to_owned();
            let guid_slice = cur.read_bytes(16)?;
            let mut guid = [0u8; 16];
            guid.copy_from_slice(guid_slice);
            let cookie = cur.read_u32()?;
            ReferenceKind::Control {
                original,
                twiddled,
                extended_name,
                extended,
                guid,
                cookie,
            }
        }
        _ => return Err("invalid reference kind tag"),
    };
    Ok(Reference { name, kind })
}

enum Op {
    AddWorkbookDocument {
        name: String,
    },
    AddWorksheetDocument {
        name: String,
    },
    RemoveDocument {
        name: String,
    },
    PutModule {
        name: String,
        kind: ModuleKind,
        code: String,
    },
    SetModuleSource {
        name: String,
        source: String,
    },
    RenameModule {
        name: String,
        to: String,
    },
    RemoveModule {
        name: String,
    },
    PutForm {
        name: String,
        frm: String,
        frx: Vec<u8>,
    },
    SetProperties {
        name: Option<String>,
        description: Option<String>,
        help_file: Option<String>,
        help_context: Option<u32>,
    },
    AddReference {
        reference: Reference,
    },
    RemoveReference {
        name: String,
    },
}

fn decode_ops(wire: &[u8]) -> Result<Vec<Op>, &'static str> {
    let mut cur = Cursor::new(wire);
    let depth = cur.read_u8()? as usize;
    if depth > MAX_WIRE_DEPTH {
        return Err("vba office ops wire exceeds maximum depth");
    }
    let count = cur.read_u32()?;
    let count_usize = usize::try_from(count).map_err(|_| "op count exceeds usize")?;
    let mut ops = Vec::with_capacity(count_usize.min(4096));
    for _ in 0..count_usize {
        let tag = cur.read_u8()?;
        let op = match tag {
            0 => Op::AddWorkbookDocument {
                name: cur.read_str()?.to_owned(),
            },
            1 => Op::AddWorksheetDocument {
                name: cur.read_str()?.to_owned(),
            },
            2 => Op::RemoveDocument {
                name: cur.read_str()?.to_owned(),
            },
            3 => {
                let name = cur.read_str()?.to_owned();
                let kind = decode_module_kind(cur.read_u8()?)?;
                let code = cur.read_str()?.to_owned();
                Op::PutModule { name, kind, code }
            }
            4 => {
                let name = cur.read_str()?.to_owned();
                let source = cur.read_str()?.to_owned();
                Op::SetModuleSource { name, source }
            }
            5 => {
                let name = cur.read_str()?.to_owned();
                let to = cur.read_str()?.to_owned();
                Op::RenameModule { name, to }
            }
            6 => Op::RemoveModule {
                name: cur.read_str()?.to_owned(),
            },
            7 => {
                let name = cur.read_str()?.to_owned();
                let frm = cur.read_str()?.to_owned();
                let frx_len = cur.read_u32()?;
                let frx = cur.read_bytes(frx_len)?.to_vec();
                Op::PutForm { name, frm, frx }
            }
            8 => {
                let name = cur.read_opt_str()?;
                let description = cur.read_opt_str()?;
                let help_file = cur.read_opt_str()?;
                let help_context = cur.read_opt_u32()?;
                Op::SetProperties {
                    name,
                    description,
                    help_file,
                    help_context,
                }
            }
            9 => Op::AddReference {
                reference: decode_reference(&mut cur)?,
            },
            10 => Op::RemoveReference {
                name: cur.read_str()?.to_owned(),
            },
            _ => return Err("invalid vba office op tag"),
        };
        ops.push(op);
    }
    cur.finish()?;
    Ok(ops)
}

fn apply_op_list(project: &mut Project, ops: Vec<Op>) -> calcvba_office::Result<()> {
    for op in ops {
        match op {
            Op::AddWorkbookDocument { name } => project.add_workbook_document(&name)?,
            Op::AddWorksheetDocument { name } => project.add_worksheet_document(&name)?,
            Op::RemoveDocument { name } => project.remove_document(&name)?,
            Op::PutModule { name, kind, code } => project.put_module(&name, kind, &code)?,
            Op::SetModuleSource { name, source } => {
                let Some(module) = project
                    .modules
                    .iter_mut()
                    .find(|m| m.name.eq_ignore_ascii_case(&name))
                else {
                    return Err(Error::Invalid(format!("no module {name:?}")));
                };
                module.source = source;
            }
            Op::RenameModule { name, to } => project.rename_module(&name, &to)?,
            Op::RemoveModule { name } => project.remove_module(&name)?,
            Op::PutForm { name, frm, frx } => project.put_form(&name, &frm, &frx)?,
            Op::SetProperties {
                name,
                description,
                help_file,
                help_context,
            } => {
                if let Some(v) = name {
                    project.properties.name = v;
                }
                if let Some(v) = description {
                    project.properties.description = v;
                }
                if let Some(v) = help_file {
                    project.properties.help_file = v;
                }
                if let Some(v) = help_context {
                    project.properties.help_context = v;
                }
            }
            Op::AddReference { reference } => project.references.push(reference),
            Op::RemoveReference { name } => project.references.retain(|r| r.name != name),
        }
    }
    Ok(())
}

fn encode_properties(buf: &mut Vec<u8>, p: &ProjectProperties) -> Result<(), &'static str> {
    push_str(buf, &p.name)?;
    buf.extend_from_slice(&p.codepage.to_le_bytes());
    buf.extend_from_slice(&p.sys_kind.to_le_bytes());
    push_opt_u32(buf, p.compat_version);
    buf.extend_from_slice(&p.lcid.to_le_bytes());
    buf.extend_from_slice(&p.lcid_invoke.to_le_bytes());
    push_str(buf, &p.description)?;
    push_str(buf, &p.help_file)?;
    buf.extend_from_slice(&p.help_context.to_le_bytes());
    buf.extend_from_slice(&p.lib_flags.to_le_bytes());
    buf.extend_from_slice(&p.version_major.to_le_bytes());
    buf.extend_from_slice(&p.version_minor.to_le_bytes());
    push_str(buf, &p.constants)?;
    Ok(())
}

fn encode_reference(buf: &mut Vec<u8>, r: &Reference) -> Result<(), &'static str> {
    push_str(buf, &r.name)?;
    match &r.kind {
        ReferenceKind::Registered { libid } => {
            buf.push(0u8);
            push_str(buf, libid)?;
        }
        ReferenceKind::Project {
            absolute,
            relative,
            major,
            minor,
        } => {
            buf.push(1u8);
            push_str(buf, absolute)?;
            push_str(buf, relative)?;
            buf.extend_from_slice(&major.to_le_bytes());
            buf.extend_from_slice(&minor.to_le_bytes());
        }
        ReferenceKind::Control {
            original,
            twiddled,
            extended_name,
            extended,
            guid,
            cookie,
        } => {
            buf.push(2u8);
            push_opt_str(buf, original.as_deref())?;
            push_str(buf, twiddled)?;
            push_opt_str(buf, extended_name.as_deref())?;
            push_str(buf, extended)?;
            buf.extend_from_slice(guid);
            buf.extend_from_slice(&cookie.to_le_bytes());
        }
    }
    Ok(())
}

fn encode_module(buf: &mut Vec<u8>, m: &Module) -> Result<(), &'static str> {
    push_str(buf, &m.name)?;
    push_str(buf, &m.stream_name)?;
    buf.push(encode_module_kind(m.kind));
    push_str(buf, &m.description)?;
    buf.extend_from_slice(&m.help_context.to_le_bytes());
    buf.push(u8::from(m.read_only));
    buf.push(u8::from(m.private));
    push_str(buf, &m.source)?;
    push_opt_str(buf, m.document_version.as_deref())?;
    buf.extend_from_slice(&m.text_offset().to_le_bytes());
    Ok(())
}

fn encode_snapshot(buf: &mut Vec<u8>, project: &Project) -> Result<(), &'static str> {
    encode_properties(buf, &project.properties)?;
    push_u32(buf, project.references.len())?;
    for r in &project.references {
        encode_reference(buf, r)?;
    }
    push_u32(buf, project.modules.len())?;
    for m in &project.modules {
        encode_module(buf, m)?;
    }
    push_str(buf, &project.project_stream)?;
    Ok(())
}

// ============================================================================
// 5 C-ABI Symbols (`bc_vba_office_*`)
// ============================================================================

/// 1. Free a Rust-allocated `BcVbaOfficeBuf`. No-op if `ptr == 0` or `cap == 0`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_vba_office_buf_free(ptr: u64, len: u64, cap: u64) {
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

/// 2. Copy bytes from a Rust-allocated `BcVbaOfficeBuf` into a caller-provided destination slice.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_vba_office_buf_copy(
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

/// 3. Read a `vbaProject.bin` blob under caller limits, either for source inspection (`for_execution == 0`)
///    or for execution (`for_execution == 1`, permitting locked projects).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_vba_office_read_bin(
    bytes_ptr: *const u8,
    bytes_len: usize,
    limits_ptr: *const u8,
    limits_len: usize,
    for_execution: u8,
    out: *mut BcVbaOfficeBuf,
    err: *mut BcVbaOfficeBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if for_execution > 1 {
        unsafe { str_into_buf("invalid for_execution flag", err) };
        return STATUS_BAD_INPUT;
    }
    let bytes = match unsafe { slice_from_raw(bytes_ptr, bytes_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let limits_wire = match unsafe { slice_from_raw(limits_ptr, limits_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let limits = match decode_limits(limits_wire) {
        Ok(l) => l,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let res = if for_execution == 1 {
        Project::read_bin_for_execution(bytes, &limits)
    } else {
        Project::read_bin_with_limits(bytes, &limits)
    };
    let project = match res {
        Ok(p) => p,
        Err(e) => return unsafe { map_office_error(e, err) },
    };
    let mut buf = Vec::new();
    if let Err(msg) = encode_snapshot(&mut buf, &project) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    match unsafe { vec_into_buf(buf, out) } {
        Ok(()) => STATUS_OK,
        Err(code) => {
            unsafe { str_into_buf("output buffer conversion failed", err) };
            code
        }
    }
}

/// 4. Replay algebraic `VbaOfficeOp` operations over `base_bin`, optionally serializing `to_bin()`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_vba_office_apply_ops(
    base_ptr: *const u8,
    base_len: usize,
    ops_ptr: *const u8,
    ops_len: usize,
    serialize: u8,
    out: *mut BcVbaOfficeBuf,
    err: *mut BcVbaOfficeBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    if serialize > 1 {
        unsafe { str_into_buf("invalid serialize flag", err) };
        return STATUS_BAD_INPUT;
    }
    let base_bin = match unsafe { slice_from_raw(base_ptr, base_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let ops_wire = match unsafe { slice_from_raw(ops_ptr, ops_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let ops = match decode_ops(ops_wire) {
        Ok(o) => o,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let mut project = match Project::read_bin(base_bin) {
        Ok(p) => p,
        Err(Error::Locked) if serialize == 0 => {
            match Project::read_bin_for_execution(base_bin, &ReadLimits::default()) {
                Ok(p) => p,
                Err(e) => return unsafe { map_office_error(e, err) },
            }
        }
        Err(e) => return unsafe { map_office_error(e, err) },
    };
    if let Err(e) = apply_op_list(&mut project, ops) {
        return unsafe { map_office_error(e, err) };
    }
    let serialized = if serialize == 1 {
        match project.to_bin() {
            Ok(bytes) => Some(bytes),
            Err(e) => return unsafe { map_office_error(e, err) },
        }
    } else {
        None
    };
    let mut buf = Vec::new();
    if let Err(msg) = encode_snapshot(&mut buf, &project) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    match serialized {
        None => buf.push(0u8),
        Some(bytes) => {
            buf.push(1u8);
            if let Err(msg) = push_u32(&mut buf, bytes.len()) {
                unsafe { str_into_buf(msg, err) };
                return STATUS_BAD_INPUT;
            }
            buf.extend_from_slice(&bytes);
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

/// 5. Replay `ops` over `base_bin` and export `(frm, frx)` for form `form_name`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bc_vba_office_form_files(
    base_ptr: *const u8,
    base_len: usize,
    ops_ptr: *const u8,
    ops_len: usize,
    name_ptr: *const u8,
    name_len: usize,
    out: *mut BcVbaOfficeBuf,
    err: *mut BcVbaOfficeBuf,
) -> i32 {
    if unsafe { init_out(out) }.is_err() || unsafe { init_out(err) }.is_err() {
        return STATUS_BAD_INPUT;
    }
    let base_bin = match unsafe { slice_from_raw(base_ptr, base_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let ops_wire = match unsafe { slice_from_raw(ops_ptr, ops_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let form_name = match unsafe { str_from_raw(name_ptr, name_len) } {
        Ok(s) => s,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let ops = match decode_ops(ops_wire) {
        Ok(o) => o,
        Err(msg) => {
            unsafe { str_into_buf(msg, err) };
            return STATUS_BAD_INPUT;
        }
    };
    let mut project = match Project::read_bin(base_bin) {
        Ok(p) => p,
        Err(e) => return unsafe { map_office_error(e, err) },
    };
    if let Err(e) = apply_op_list(&mut project, ops) {
        return unsafe { map_office_error(e, err) };
    }
    let (frm, frx) = match project.form_files(form_name) {
        Ok(pair) => pair,
        Err(e) => return unsafe { map_office_error(e, err) },
    };
    let mut buf = Vec::new();
    if let Err(msg) = push_str(&mut buf, &frm) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    if let Err(msg) = push_u32(&mut buf, frx.len()) {
        unsafe { str_into_buf(msg, err) };
        return STATUS_BAD_INPUT;
    }
    buf.extend_from_slice(&frx);
    match unsafe { vec_into_buf(buf, out) } {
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
    use calcvba_ovba::cfb::{Compound, EntryKind};
    use calcvba_ovba::cfb_write::Node;
    use calcvba_ovba::{SourceModule, SourceModuleKind};
    use std::ptr;

    fn copy_and_free(buf: BcVbaOfficeBuf) -> Vec<u8> {
        let len = usize::try_from(buf.len).unwrap();
        let mut dst = vec![0u8; len];
        let rc = unsafe {
            bc_vba_office_buf_copy(buf.ptr, buf.len, buf.cap, dst.as_mut_ptr(), dst.len())
        };
        assert_eq!(rc, STATUS_OK);
        unsafe { bc_vba_office_buf_free(buf.ptr, buf.len, buf.cap) };
        dst
    }

    fn default_limits_wire() -> Vec<u8> {
        let l = ReadLimits::default();
        let mut w = Vec::with_capacity(48);
        for v in [
            l.workbook_bytes,
            l.project_bytes,
            l.directory_bytes,
            l.modules,
            l.module_bytes,
            l.total_source_bytes,
        ] {
            w.extend_from_slice(&(v as u64).to_le_bytes());
        }
        w
    }

    fn sample_bin() -> Vec<u8> {
        calcvba_ovba::write_project(&[
            SourceModule {
                name: "ThisWorkbook",
                kind: SourceModuleKind::Workbook,
                source: "",
            },
            SourceModule {
                name: "Sheet1",
                kind: SourceModuleKind::Worksheet,
                source: "",
            },
            SourceModule {
                name: "Module1",
                kind: SourceModuleKind::Standard,
                source: "Public Function AddOne(x)\nAddOne = x + 1\nEnd Function\n",
            },
        ])
        .expect("write_project")
    }

    fn lock_project_bin(base: &[u8]) -> Vec<u8> {
        let cfb = Compound::open(base).expect("open base");
        let mut vba_children = Vec::new();
        let mut top = Vec::new();
        for entry in cfb.entries() {
            if entry.kind != EntryKind::Stream {
                continue;
            }
            let mut data = cfb.read(&entry.path).unwrap().unwrap();
            if entry.path.eq_ignore_ascii_case("PROJECT") {
                let mut prefixed = b"CMG=\"0000\"\r\n".to_vec();
                prefixed.extend_from_slice(&data);
                data = prefixed;
            }
            if let Some(leaf) = entry.path.strip_prefix("VBA/") {
                vba_children.push((leaf.to_owned(), Node::Stream(data)));
            } else {
                top.push((entry.path.clone(), Node::Stream(data)));
            }
        }
        top.push(("VBA".to_owned(), Node::Storage(vba_children)));
        calcvba_ovba::cfb_write::write(top).expect("cfb write locked")
    }

    #[test]
    fn null_zero_corrupt_utf8_and_depth_refusals_return_status_5() {
        unsafe {
            bc_vba_office_buf_free(0, 0, 0);
            bc_vba_office_buf_free(0, 5, 5);
            bc_vba_office_buf_free(0x1000, 10, 0);
            bc_vba_office_buf_free(0x1000, 20, 10);
        }
        assert_eq!(
            unsafe { bc_vba_office_buf_copy(0, 0, 0, ptr::null_mut(), 0) },
            STATUS_OK
        );
        assert_eq!(
            unsafe { bc_vba_office_buf_copy(0, 1, 1, ptr::null_mut(), 1) },
            STATUS_BAD_INPUT
        );

        let mut out = BcVbaOfficeBuf::EMPTY;
        let mut err = BcVbaOfficeBuf::EMPTY;
        let lim = default_limits_wire();

        // Null out/err pointers
        assert_eq!(
            unsafe {
                bc_vba_office_read_bin(
                    ptr::null(),
                    0,
                    lim.as_ptr(),
                    lim.len(),
                    0,
                    ptr::null_mut(),
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe {
                bc_vba_office_apply_ops(
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    0,
                    ptr::null_mut(),
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        assert_eq!(
            unsafe {
                bc_vba_office_form_files(
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    ptr::null(),
                    0,
                    &mut out,
                    ptr::null_mut(),
                )
            },
            STATUS_BAD_INPUT
        );

        // Invalid for_execution flag & bad limits len
        assert_eq!(
            unsafe {
                bc_vba_office_read_bin(ptr::null(), 0, lim.as_ptr(), lim.len(), 2, &mut out, &mut err)
            },
            STATUS_BAD_INPUT
        );
        assert!(!copy_and_free(err).is_empty());

        assert_eq!(
            unsafe {
                bc_vba_office_read_bin(ptr::null(), 0, lim.as_ptr(), 12, 0, &mut out, &mut err)
            },
            STATUS_BAD_INPUT
        );
        assert!(!copy_and_free(err).is_empty());

        // Depth > 128 on ops wire
        let mut deep_ops = vec![129u8];
        deep_ops.extend_from_slice(&0u32.to_le_bytes());
        let base = sample_bin();
        assert_eq!(
            unsafe {
                bc_vba_office_apply_ops(
                    base.as_ptr(),
                    base.len(),
                    deep_ops.as_ptr(),
                    deep_ops.len(),
                    0,
                    &mut out,
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        let msg = String::from_utf8(copy_and_free(err)).unwrap();
        assert!(msg.contains("depth"));

        // Invalid UTF-8 in form_name
        let empty_ops = vec![0u8, 0, 0, 0, 0];
        let bad_utf8 = [0xFFu8, 0xFEu8];
        assert_eq!(
            unsafe {
                bc_vba_office_form_files(
                    base.as_ptr(),
                    base.len(),
                    empty_ops.as_ptr(),
                    empty_ops.len(),
                    bad_utf8.as_ptr(),
                    bad_utf8.len(),
                    &mut out,
                    &mut err,
                )
            },
            STATUS_BAD_INPUT
        );
        assert!(!copy_and_free(err).is_empty());
    }

    #[test]
    fn read_bin_locked_and_execution_fallback() {
        let base = sample_bin();
        let locked = lock_project_bin(&base);
        let lim = default_limits_wire();
        let mut out = BcVbaOfficeBuf::EMPTY;
        let mut err = BcVbaOfficeBuf::EMPTY;

        // Source mode rejects locked project with STATUS_LOCKED (8)
        let rc = unsafe {
            bc_vba_office_read_bin(
                locked.as_ptr(),
                locked.len(),
                lim.as_ptr(),
                lim.len(),
                0,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_LOCKED);
        let _ = copy_and_free(out);
        let _ = copy_and_free(err);

        // Execution mode loads locked project cleanly
        let rc = unsafe {
            bc_vba_office_read_bin(
                locked.as_ptr(),
                locked.len(),
                lim.as_ptr(),
                lim.len(),
                1,
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_OK);
        let snap = copy_and_free(out);
        let _ = copy_and_free(err);
        assert!(!snap.is_empty());
    }

    #[test]
    fn apply_ops_round_trip_all_mutations() {
        let base = sample_bin();
        let mut ops = Vec::new();
        ops.push(0u8); // depth = 0
        ops.extend_from_slice(&8u32.to_le_bytes()); // 8 ops

        // 1. AddWorksheetDocument("Sheet2")
        ops.push(1u8);
        push_str(&mut ops, "Sheet2").unwrap();
        // 2. PutModule("ModNew", Standard, "Sub Hi()\nEnd Sub\n")
        ops.push(3u8);
        push_str(&mut ops, "ModNew").unwrap();
        ops.push(0u8);
        push_str(&mut ops, "Sub Hi()\nEnd Sub\n").unwrap();
        // 3. SetModuleSource("sheet2", chart VB_Base)
        ops.push(4u8);
        push_str(&mut ops, "sheet2").unwrap();
        push_str(
            &mut ops,
            "Attribute VB_Name = \"Sheet2\"\r\nAttribute VB_Base = \"0{00020821-0000-0000-C000-000000000046}\"\r\n",
        )
        .unwrap();
        // 4. RenameModule("ModNew", "ModRenamed")
        ops.push(5u8);
        push_str(&mut ops, "ModNew").unwrap();
        push_str(&mut ops, "ModRenamed").unwrap();
        // 5. SetProperties
        ops.push(8u8);
        push_opt_str(&mut ops, Some("RenamedProj")).unwrap();
        push_opt_str(&mut ops, Some("Bridge test")).unwrap();
        push_opt_str(&mut ops, None).unwrap();
        push_opt_u32(&mut ops, Some(42));
        // 6. AddReference(Registered)
        ops.push(9u8);
        push_str(&mut ops, "TestRef").unwrap();
        ops.push(0u8);
        push_str(
            &mut ops,
            "*\\G{00020430-0000-0000-C000-000000000046}#2.0#0#C:\\Windows\\SysWOW64\\stdole2.tlb#OLE Automation",
        )
        .unwrap();
        // 7. RemoveReference("TestRef")
        ops.push(10u8);
        push_str(&mut ops, "TestRef").unwrap();
        // 8. RemoveModule("ModRenamed")
        ops.push(6u8);
        push_str(&mut ops, "ModRenamed").unwrap();

        let mut out = BcVbaOfficeBuf::EMPTY;
        let mut err = BcVbaOfficeBuf::EMPTY;
        let rc = unsafe {
            bc_vba_office_apply_ops(
                base.as_ptr(),
                base.len(),
                ops.as_ptr(),
                ops.len(),
                1,
                &mut out,
                &mut err,
            )
        };
        let err_bytes = copy_and_free(err);
        assert_eq!(
            rc,
            STATUS_OK,
            "apply_ops failed: {}",
            String::from_utf8_lossy(&err_bytes)
        );
        let result_wire = copy_and_free(out);
        assert!(result_wire.len() > 32);

        // Missing form returns STATUS_INVALID (2)
        let empty_ops = vec![0u8, 0, 0, 0, 0];
        let fname = "NoSuchForm";
        let rc = unsafe {
            bc_vba_office_form_files(
                base.as_ptr(),
                base.len(),
                empty_ops.as_ptr(),
                empty_ops.len(),
                fname.as_ptr(),
                fname.len(),
                &mut out,
                &mut err,
            )
        };
        assert_eq!(rc, STATUS_INVALID);
        let _ = copy_and_free(out);
        assert!(String::from_utf8(copy_and_free(err)).unwrap().contains("no such form"));
    }
}
