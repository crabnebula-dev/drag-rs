// Copyright 2023-2023 CrabNebula Ltd.
// SPDX-License-Identifier: Apache-2.0
// SPDX-License-Identifier: MIT

use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use crate::{CursorPosition, DragItem, DragMode, DragResult, Image, Options};

use std::{
    ffi::c_void,
    iter::once,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::Once,
};
use windows::{
    core::*,
    Win32::{
        Foundation::*,
        Graphics::Gdi::{GetObjectW, BITMAP},
        System::Com::*,
        System::Memory::*,
        System::Ole::{DoDragDrop, OleInitialize},
        System::Ole::{
            IDropSource, IDropSource_Impl, CF_HDROP, DROPEFFECT, DROPEFFECT_COPY, DROPEFFECT_MOVE,
        },
        System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS},
        UI::{
            Shell::{
                BHID_DataObject, CLSID_DragDropHelper, Common, IDragSourceHelper, IShellItemArray,
                SHCreateDataObject, SHCreateShellItemArrayFromIDLists, DROPFILES, SHDRAGIMAGE,
            },
            WindowsAndMessaging::GetCursorPos,
        },
    },
};

mod image;
mod verbatim;

static mut OLE_RESULT: Result<()> = Ok(());
static OLE_UNINITIALIZE: Once = Once::new();
fn init_ole() {
    OLE_UNINITIALIZE.call_once(|| {
        unsafe {
            OLE_RESULT = OleInitialize(Some(std::ptr::null_mut()));
        }
        // I guess we never deinitialize for now?
        // OleUninitialize
    });
}

#[implement(IDataObject)]
struct DataObject {
    files: Vec<PathBuf>,
    inner_shell_obj: IDataObject,
}

#[implement(IDropSource)]
struct DropSource(());

#[implement(IDropSource)]
struct DummyDropSource(());

impl DropSource {
    fn new() -> Self {
        Self(())
    }
}

#[allow(non_snake_case)]
impl IDropSource_Impl for DropSource {
    fn QueryContinueDrag(&self, fescapepressed: BOOL, grfkeystate: MODIFIERKEYS_FLAGS) -> HRESULT {
        if fescapepressed.as_bool() {
            DRAGDROP_S_CANCEL
        } else if (grfkeystate & MK_LBUTTON) == MODIFIERKEYS_FLAGS(0) {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }

    fn GiveFeedback(&self, _dweffect: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

impl DummyDropSource {
    fn new() -> Self {
        Self(())
    }
}

#[allow(non_snake_case)]
impl IDropSource_Impl for DummyDropSource {
    fn QueryContinueDrag(&self, fescapepressed: BOOL, grfkeystate: MODIFIERKEYS_FLAGS) -> HRESULT {
        if fescapepressed.as_bool() || (grfkeystate & MK_LBUTTON) == MODIFIERKEYS_FLAGS(0) {
            DRAGDROP_S_CANCEL
        } else {
            S_OK
        }
    }

    fn GiveFeedback(&self, _dweffect: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

impl DataObject {
    // This will be used for sharing text between applications
    #[allow(dead_code)]
    fn new(files: Vec<PathBuf>) -> Self {
        unsafe {
            Self {
                files,
                inner_shell_obj: SHCreateDataObject(None, None, None).unwrap(),
            }
        }
    }

    fn is_supported_format(pformatetc: *const FORMATETC) -> bool {
        if let Some(format_etc) = unsafe { pformatetc.as_ref() } {
            !(format_etc.tymed as i32 != TYMED_HGLOBAL.0
                || format_etc.cfFormat != CF_HDROP.0
                || format_etc.dwAspect != DVASPECT_CONTENT.0)
        } else {
            false
        }
    }

    fn clone_drop_hglobal(&self) -> Result<HGLOBAL> {
        let mut buffer = Vec::new();
        for path in &self.files {
            let wide_path: Vec<u16> = path.as_os_str().encode_wide().chain(once(0)).collect();
            buffer.extend(wide_path);
        }
        buffer.push(0);
        let size = std::mem::size_of::<DROPFILES>() + buffer.len() * 2;
        let handle = get_hglobal(size, buffer)?;
        Ok(handle)
    }
}

#[allow(non_snake_case)]
impl IDataObject_Impl for DataObject {
    fn GetData(&self, pformatetc: *const FORMATETC) -> Result<STGMEDIUM> {
        unsafe {
            if Self::is_supported_format(pformatetc) {
                Ok(STGMEDIUM {
                    tymed: TYMED_HGLOBAL.0 as u32,
                    u: STGMEDIUM_0 {
                        hGlobal: self.clone_drop_hglobal()?,
                    },
                    pUnkForRelease: std::mem::ManuallyDrop::new(None),
                })
            } else {
                self.inner_shell_obj.GetData(pformatetc)
            }
        }
    }

    fn GetDataHere(&self, _pformatetc: *const FORMATETC, _pmedium: *mut STGMEDIUM) -> Result<()> {
        Err(Error::new(DV_E_FORMATETC, HSTRING::new()))
    }

    fn QueryGetData(&self, pformatetc: *const FORMATETC) -> HRESULT {
        unsafe {
            if Self::is_supported_format(pformatetc) {
                S_OK
            } else {
                self.inner_shell_obj.QueryGetData(pformatetc)
            }
        }
    }

    fn GetCanonicalFormatEtc(
        &self,
        _pformatectin: *const FORMATETC,
        pformatetcout: *mut FORMATETC,
    ) -> HRESULT {
        unsafe { (*pformatetcout).ptd = std::ptr::null_mut() };
        E_NOTIMPL
    }

    fn SetData(
        &self,
        pformatetc: *const FORMATETC,
        pmedium: *const STGMEDIUM,
        frelease: BOOL,
    ) -> Result<()> {
        unsafe { self.inner_shell_obj.SetData(pformatetc, pmedium, frelease) }
    }

    fn EnumFormatEtc(&self, _dwdirection: u32) -> Result<IEnumFORMATETC> {
        Err(Error::new(E_NOTIMPL, HSTRING::new()))
    }

    fn DAdvise(
        &self,
        _pformatetc: *const FORMATETC,
        _advf: u32,
        _padvsink: Option<&IAdviseSink>,
    ) -> Result<u32> {
        Err(Error::new(OLE_E_ADVISENOTSUPPORTED, HSTRING::new()))
    }

    fn DUnadvise(&self, _dwconnection: u32) -> Result<()> {
        Err(Error::new(OLE_E_ADVISENOTSUPPORTED, HSTRING::new()))
    }

    fn EnumDAdvise(&self) -> Result<IEnumSTATDATA> {
        Err(Error::new(OLE_E_ADVISENOTSUPPORTED, HSTRING::new()))
    }
}

pub fn start_drag<W: HasWindowHandle, F: Fn(DragResult, CursorPosition) + Send + 'static>(
    handle: &W,
    item: DragItem,
    image: Image,
    on_drop_callback: F,
    options: Options,
) -> crate::Result<()> {
    if let Ok(RawWindowHandle::Win32(_w)) = handle.window_handle().map(|h| h.as_raw()) {
        match item {
            DragItem::Files(files) => {
                init_ole();
                unsafe {
                    #[allow(static_mut_refs)]
                    if let Err(e) = &OLE_RESULT {
                        return Err(e.clone().into());
                    }
                }

                let paths = drag_paths(files)?;

                let data_object: IDataObject = get_file_data_object(&paths)?;
                let drop_source: IDropSource = DropSource::new().into();

                unsafe {
                    if let Some(drag_image) = get_drag_image(image) {
                        if let Ok(helper) =
                            create_instance::<IDragSourceHelper>(&CLSID_DragDropHelper)
                        {
                            let _ = helper.InitializeFromBitmap(&drag_image, &data_object);
                        }
                    }

                    let mut out_dropeffect = DROPEFFECT::default();
                    let effect = match options.mode {
                        DragMode::Copy => DROPEFFECT_COPY,
                        DragMode::Move => DROPEFFECT_MOVE,
                    };

                    let drop_result =
                        DoDragDrop(&data_object, &drop_source, effect, &mut out_dropeffect);
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt)?;
                    if drop_result == DRAGDROP_S_DROP {
                        on_drop_callback(DragResult::Dropped, CursorPosition { x: pt.x, y: pt.y });
                    } else {
                        // DRAGDROP_S_CANCEL
                        on_drop_callback(DragResult::Cancel, CursorPosition { x: pt.x, y: pt.y });
                    }
                }
            }
            DragItem::Data { .. } => {
                init_ole();
                unsafe {
                    #[allow(static_mut_refs)]
                    if let Err(e) = &OLE_RESULT {
                        return Err(e.clone().into());
                    }
                }

                let paths = vec![dunce::canonicalize("./")?];

                let data_object: IDataObject = get_file_data_object(&paths)?;
                let drop_source: IDropSource = DummyDropSource::new().into();

                unsafe {
                    if let Some(drag_image) = get_drag_image(image) {
                        if let Ok(helper) =
                            create_instance::<IDragSourceHelper>(&CLSID_DragDropHelper)
                        {
                            let _ = helper.InitializeFromBitmap(&drag_image, &data_object);
                        }
                    }

                    let mut out_dropeffect = DROPEFFECT::default();
                    let drop_result = DoDragDrop(
                        &data_object,
                        &drop_source,
                        DROPEFFECT_COPY,
                        &mut out_dropeffect,
                    );
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt)?;
                    if drop_result == DRAGDROP_S_DROP {
                        on_drop_callback(DragResult::Dropped, CursorPosition { x: pt.x, y: pt.y });
                    } else {
                        // DRAGDROP_S_CANCEL
                        on_drop_callback(DragResult::Cancel, CursorPosition { x: pt.x, y: pt.y });
                    }
                }
            }
        }
        Ok(())
    } else {
        Err(crate::Error::UnsupportedWindowHandle)
    }
}

fn get_drag_image(image: Image) -> Option<SHDRAGIMAGE> {
    let hbitmap = match image {
        Image::Raw(bytes) => image::read_bytes_to_hbitmap(&bytes).ok(),
        Image::File(path) => image::read_path_to_hbitmap(&path).ok(),
    };
    hbitmap.map(|hbitmap| unsafe {
        // get image size
        let mut bitmap: BITMAP = BITMAP::default();
        let (width, height) = if 0
            == GetObjectW(
                hbitmap,
                std::mem::size_of::<BITMAP>() as i32,
                Some(&mut bitmap as *mut BITMAP as *mut c_void),
            ) {
            (128, 128)
        } else {
            (bitmap.bmWidth, bitmap.bmHeight)
        };

        SHDRAGIMAGE {
            sizeDragImage: SIZE {
                cx: width,
                cy: height,
            },
            ptOffset: POINT { x: 0, y: 0 },
            hbmpDragImage: hbitmap,
            crColorKey: COLORREF(0x00000000),
        }
    })
}

fn get_hglobal(size: usize, buffer: Vec<u16>) -> Result<HGLOBAL> {
    let handle = unsafe { GlobalAlloc(GMEM_FIXED, size).unwrap() };
    let ptr = unsafe { GlobalLock(handle) };

    let header = ptr as *mut DROPFILES;
    unsafe {
        (*header).pFiles = std::mem::size_of::<DROPFILES>() as u32;
        (*header).fWide = BOOL(1);
        std::ptr::copy(
            buffer.as_ptr() as *const c_void,
            ptr.add(std::mem::size_of::<DROPFILES>()),
            buffer.len() * 2,
        );
        GlobalUnlock(handle)
    }?;
    Ok(handle)
}

pub fn create_instance<T: Interface + ComInterface>(clsid: &GUID) -> Result<T> {
    unsafe { CoCreateInstance(clsid, None, CLSCTX_ALL) }
}

fn get_file_data_object(paths: &[PathBuf]) -> crate::Result<IDataObject> {
    unsafe {
        let shell_item_array = get_shell_item_array(paths)?;
        Ok(shell_item_array.BindToHandler(None, &BHID_DataObject)?)
    }
}

fn get_shell_item_array(paths: &[PathBuf]) -> crate::Result<IShellItemArray> {
    unsafe {
        let mut list: Vec<*const Common::ITEMIDLIST> = Vec::with_capacity(paths.len());
        for path in paths {
            match get_file_item_id(path) {
                Ok(pidl) => list.push(pidl.cast_const()),
                Err(e) => {
                    for pidl in &list {
                        CoTaskMemFree(Some(*pidl as *const _ as *mut _));
                    }
                    return Err(e);
                }
            }
        }
        let result = SHCreateShellItemArrayFromIDLists(&list);
        for pidl in &list {
            CoTaskMemFree(Some(*pidl as *const _ as *mut _));
        }
        Ok(result?)
    }
}

/// The paths to hand the shell for `files`.
///
/// A file that is not there fails here, with the I/O error, before anything
/// reaches the shell, which would answer with a null item for it.
///
/// An absolute path is already what the shell wants. Canonicalizing it is
/// what breaks it: `dunce` keeps the verbatim `\\?\` form for network paths,
/// for paths over `MAX_PATH` and for reserved names such as `CON`, none of
/// which the shell can parse in that form, and it fails outright on
/// FUSE-backed volumes with ERROR_UNRECOGNIZED_VOLUME.
fn drag_paths(files: Vec<PathBuf>) -> crate::Result<Vec<PathBuf>> {
    let mut paths = Vec::with_capacity(files.len());
    for f in files {
        std::fs::metadata(&f)?;
        if f.is_absolute() {
            paths.push(f);
        } else {
            paths.push(dunce::canonicalize(&f).unwrap_or(f));
        }
    }
    Ok(paths)
}

/// A path as `ILCreateFromPathW` takes it: UTF-16, NUL-terminated, and
/// without a verbatim `\\?\` prefix, which it cannot parse. A caller that
/// canonicalized its paths with `std::fs::canonicalize` hands over that form
/// for every path.
fn shell_path(path: &Path) -> Vec<u16> {
    let wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    verbatim::strip_prefix(&wide)
        .into_iter()
        .chain(once(0))
        .collect()
}

fn get_file_item_id(path: &Path) -> crate::Result<*mut Common::ITEMIDLIST> {
    unsafe {
        let wide_path = shell_path(path);
        let pidl =
            windows::Win32::UI::Shell::ILCreateFromPathW(PCWSTR::from_raw(wide_path.as_ptr()));
        if pidl.is_null() {
            Err(crate::Error::InvalidShellPath(path.to_path_buf()))
        } else {
            Ok(pidl)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_file_item_id_returns_error_for_nonexistent_path() {
        let path = PathBuf::from(r"C:\__nonexistent_drag_rs_test_path__\file.txt");
        let result = get_file_item_id(&path);
        assert!(result.is_err());
    }

    #[test]
    fn get_file_item_id_returns_error_for_unc_nonexistent() {
        let path = PathBuf::from(r"\\nonexistent_server_drag_rs\share\file.png");
        let result = get_file_item_id(&path);
        assert!(result.is_err());
    }

    #[test]
    fn get_shell_item_array_returns_error_for_invalid_paths() {
        let paths = vec![PathBuf::from(r"C:\__nonexistent_drag_rs_test__\a.txt")];
        let result = get_shell_item_array(&paths);
        assert!(result.is_err());
    }

    #[test]
    fn get_file_data_object_returns_error_not_panic_for_bad_paths() {
        let paths = vec![PathBuf::from(r"\\nonexistent_server\share\file.png")];
        let result = get_file_data_object(&paths);
        assert!(result.is_err());
    }

    #[test]
    fn get_file_item_id_succeeds_for_existing_file() {
        let path = PathBuf::from(r"C:\Windows\System32\notepad.exe");
        let result = get_file_item_id(&path);
        assert!(result.is_ok());
    }

    #[test]
    fn a_missing_file_is_an_error_rather_than_a_panic() {
        let missing = PathBuf::from(r"C:\__nonexistent_drag_rs_test__\a.txt");
        let result = drag_paths(vec![missing]);
        assert!(
            matches!(&result, Err(crate::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound),
            "expected NotFound, got {result:?}"
        );
    }

    #[test]
    fn an_absolute_path_is_passed_as_given() {
        let exe = std::env::current_exe().expect("current exe");
        assert_eq!(drag_paths(vec![exe.clone()]).unwrap(), vec![exe]);
    }

    #[test]
    fn a_local_path_resolves_to_a_shell_item() {
        let exe = std::env::current_exe().expect("current exe");
        assert!(get_file_item_id(&exe).is_ok());
    }

    #[test]
    fn a_path_longer_than_max_path_resolves_to_a_shell_item() {
        let root = std::env::temp_dir().join(format!("drag-rs-{}", std::process::id()));
        let dir = root.join("a".repeat(120)).join("b".repeat(120));
        // `std::fs` reaches a path this long through the verbatim form itself.
        std::fs::create_dir_all(&dir).expect("create a long directory");
        let file = dir.join("file.txt");
        std::fs::write(&file, b"").expect("create a file in it");

        let paths = drag_paths(vec![file.clone()]);
        let resolved = matches!(&paths, Ok(paths) if get_file_item_id(&paths[0]).is_ok());
        let _ = std::fs::remove_dir_all(&root);

        assert!(file.as_os_str().len() > 260, "{}", file.display());
        assert_eq!(paths.ok(), Some(vec![file.clone()]));
        assert!(resolved, "the shell refused {}", file.display());
    }

    #[test]
    fn a_verbatim_path_resolves_to_a_shell_item() {
        // What a caller gets from `std::fs::canonicalize`.
        let exe = std::env::current_exe().expect("current exe");
        let verbatim = std::fs::canonicalize(&exe).expect("canonicalize");
        assert!(
            verbatim.as_os_str().to_string_lossy().starts_with(r"\\?\"),
            "expected a verbatim path, got {}",
            verbatim.display()
        );
        assert!(get_file_item_id(&verbatim).is_ok());
    }
}
