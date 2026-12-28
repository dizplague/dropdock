//! Feasibility check for the PRD's main risk: one drag holding files from several folders.
//!
//! Builds the shell data object the same way the `drag` crate does and reads it back
//! as a drop target would. The mouse gesture itself still needs the manual test.
#![cfg(windows)]
#![allow(unsafe_code)]

use std::{ffi::OsString, fs, os::windows::ffi::OsStringExt, path::PathBuf};

use windows::{
    Win32::{
        System::{
            Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, TYMED_HGLOBAL},
            Ole::{CF_HDROP, OleInitialize, ReleaseStgMedium},
        },
        UI::Shell::{
            BHID_DataObject, Common::ITEMIDLIST, DragQueryFileW, HDROP, ILCreateFromPathW, ILFree,
            SHCreateShellItemArrayFromIDLists,
        },
    },
    core::HSTRING,
};

fn dropped_paths(files: &[PathBuf]) -> Vec<PathBuf> {
    // SAFETY: OLE is initialised on this thread first. Every ID list is checked for null, stays
    // alive until the item array has copied it, and is freed once. The storage medium comes from
    // a successful `GetData` for `CF_HDROP`, so `hGlobal` is the active union field and is a
    // valid HDROP until it is released.
    unsafe {
        OleInitialize(None).expect("OLE");
        let lists: Vec<*const ITEMIDLIST> = files
            .iter()
            .map(|file| {
                let list = ILCreateFromPathW(&HSTRING::from(file.as_os_str()));
                assert!(!list.is_null(), "no shell item for {}", file.display());
                list.cast_const()
            })
            .collect();
        let array = SHCreateShellItemArrayFromIDLists(&lists).expect("item array");
        for list in lists {
            ILFree(Some(list));
        }
        let data: IDataObject = array
            .BindToHandler(None, &BHID_DataObject)
            .expect("data object");
        let format = FORMATETC {
            cfFormat: CF_HDROP.0,
            ptd: std::ptr::null_mut(),
            dwAspect: DVASPECT_CONTENT.0,
            lindex: -1,
            tymed: TYMED_HGLOBAL.0.cast_unsigned(),
        };
        let mut medium = data
            .GetData(&raw const format)
            .expect("CF_HDROP is offered");
        let drop = HDROP(medium.u.hGlobal.0);
        let count = DragQueryFileW(drop, u32::MAX, None);
        let paths = (0..count)
            .map(|index| {
                let length = DragQueryFileW(drop, index, None) as usize;
                let mut buffer = vec![0; length + 1];
                DragQueryFileW(drop, index, Some(&mut buffer));
                PathBuf::from(OsString::from_wide(&buffer[..length]))
            })
            .collect();
        ReleaseStgMedium(&raw mut medium);
        paths
    }
}

#[test]
fn one_drag_can_hold_files_from_different_folders() {
    let root = tempfile::TempDir::new().unwrap();
    // The runner's temp path may be in 8.3 form, which the shell expands.
    let base = PathBuf::from(
        root.path()
            .canonicalize()
            .unwrap()
            .to_str()
            .unwrap()
            .trim_start_matches(r"\\?\"),
    );
    let files: Vec<PathBuf> = [
        "logos/logo.png",
        "docs/deep/guide.pdf",
        "mockups/é 日本.jpg",
    ]
    .iter()
    .map(|name| {
        let path = base.join(name.replace('/', r"\"));
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, "x").unwrap();
        path
    })
    .collect();
    let mut actual = dropped_paths(&files);
    let mut expected = files;
    actual.sort();
    expected.sort();
    assert_eq!(actual, expected);
}
