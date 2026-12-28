//! Windows: registering Slerp with Explorer for the current user, without
//! administrator rights: the thumbnail handler's COM classes, the handler
//! key for each extension whose thumbnails the user wants from Slerp,
//! ProgIDs that put the viewer in "Open with" and name each format in
//! Explorer's Type column, and the capabilities that list Slerp in
//! Settings > Default apps.
//!
//! Everything lives under `HKEY_CURRENT_USER\Software`, which Windows merges
//! over the machine-wide classes, so the user's entries win and removing
//! them brings back whatever the machine has.  A per-user handler another
//! program registered for an extension is recorded before Slerp replaces
//! it, and put back when Slerp's thumbnails for it are switched off.
//!
//! Windows 10 and 11 keep the user's default app for an extension in a
//! `UserChoice` key protected by a hash that only Windows' own settings
//! write, so no program may set a default silently: Slerp offers itself
//! in "Open with" and opens the Default apps page for the user to choose.
//!
//! The registry changes are worked out as plain data ([`writes`],
//! [`removals`]) so they can be checked on any platform; the rest of the
//! module makes them on Windows.  `slerp.exe register`,
//! `DllRegisterServer`, `slerp associate` and the viewer's File Types page
//! all come through here.

use slerp_core::choices::Choices;
use slerp_formats::{FORMATS, Format, WINDOWS};

/// The thumbnail handler's class id.  It runs in Explorer's own process
/// (`DisableProcessIsolation`), the only way Explorer hands a handler the
/// file's path rather than a stream of its bytes, which models with
/// separate `.bin`, texture, `.lit` or skin files need.  It draws nothing
/// there: the work happens in the thumbnail helper process.
pub const THUMBNAIL_CLSID: &str = "{1F742344-7356-4426-940A-FEDDD3F29297}";

/// The same handler under a class id that stays in Explorer's isolated
/// thumbnail process, for `.png`: ordinary PNGs are handed to Windows'
/// own decoder, which belongs in the isolated process as before.
pub const ISOLATED_CLSID: &str = "{7D3362EB-7B17-4B74-879A-444C3B2B23A8}";

/// The shell's id for thumbnail handlers (the `IThumbnailProvider`
/// interface id): an extension's `ShellEx\{this}` key names its handler.
pub const THUMBNAIL_HANDLER_KEY: &str = "{e357fccd-a995-4576-b01f-234630154e96}";

/// The ProgID of extensions that several formats share, which has a general
/// description.  Slerp 0.2.1 and earlier used it for every extension, so it
/// is always registered: a default app chosen then names it.
pub const PROG_ID: &str = "Slerp.Asset";

/// What [`PROG_ID`]'s files are called.
const GENERAL_TYPE: &str = "Game or 3D asset";

/// What every ProgID of Slerp's starts with.
const PROG_ID_PREFIX: &str = "Slerp.";

/// Where the classes live inside `HKEY_CURRENT_USER`.
const CLASSES: &str = r"Software\Classes";

/// Slerp's capabilities, which Settings > Default apps lists.
const CAPABILITIES: &str = r"Software\Slerp\Capabilities";

/// The list of applications that have capabilities.
const REGISTERED_APPLICATIONS: &str = r"Software\RegisteredApplications";

/// Slerp's name in [`REGISTERED_APPLICATIONS`] and in Settings.
pub const APP_NAME: &str = "Slerp";

/*┌─────────────────╮
| Plan            |
└─────────────────╯*/
//region Plan

/// The extensions to register: those with Slerp's thumbnails, and those
/// offering the viewer in "Open with".  Lower case, without dots, each
/// once; only single-part extensions, since Windows matches the last part
/// alone (`.nii.gz` would mean every `.gz`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    pub thumbnails: Vec<&'static str>,
    pub open_with: Vec<&'static str>,
}

/// The extensions Explorer asks for `format`'s thumbnails by.  The formats of
/// data PNGs have none of their own.
fn thumbnail_extensions(format: &Format) -> Vec<&'static str> {
    if matches!(format.id, "png-16bit" | "heightmap") { vec!["png"] } else { format.simple_extensions() }
}

/// The ProgID and description of a format: `Slerp.glb`, "glTF binary model (GLB)".
/// Explorer shows the description in its Type column when Slerp opens the
/// file.
fn format_prog_id(format: &Format) -> String {
    format!("{PROG_ID_PREFIX}{}", format.id.replace('-', ""))
}

/// The ProgID for `.ext`: its format's, or the general one when several
/// formats share it, since only the content tells those apart.
pub fn prog_id(ext: &str) -> String {
    let mut formats = FORMATS.iter().filter(|f| f.simple_extensions().contains(&ext));
    match (formats.next(), formats.next()) {
        (Some(only), None) => format_prog_id(only),
        _ => PROG_ID.to_owned(),
    }
}

/// Every ProgID with its description.
fn prog_ids() -> impl Iterator<Item = (String, &'static str)> {
    let formats = FORMATS.iter().filter(|f| !f.simple_extensions().is_empty());
    std::iter::once((PROG_ID.to_owned(), GENERAL_TYPE)).chain(formats.map(|f| (format_prog_id(f), f.name)))
}

/// Extensions no app of Windows opens, although one opens the format's other
/// extensions (see [`slerp_formats::Format::viewers`]): compressed enhanced
/// metafiles and an older name for JPEG XR.  Slerp is offered for them.
const WITHOUT_AN_APP: [&str; 2] = ["emz", "hdp"];

impl Selection {
    /// What `choices` ask for.  `.png` gets Slerp's (isolated) handler when
    /// 16-bit greyscale heightmaps are on: Explorer can't tell a heightmap
    /// from a photo by name, so the handler looks inside and hands
    /// ordinary PNGs to Windows' own thumbnailer.
    pub fn from_choices(choices: &Choices) -> Selection {
        let mut sel = Selection::default();
        for f in FORMATS {
            if choices.thumbnails_on(f, WINDOWS) {
                for e in thumbnail_extensions(f) {
                    if !sel.thumbnails.contains(&e) {
                        sel.thumbnails.push(e);
                    }
                }
            }
            let offered = f.offered_on(WINDOWS) || choices.open_by_default(f);
            for e in f.simple_extensions() {
                if (offered || WITHOUT_AN_APP.contains(&e)) && !sel.open_with.contains(&e) {
                    sel.open_with.push(e);
                }
            }
        }
        sel
    }

    /// Every extension Slerp could register, for undoing all of it.
    pub fn everything() -> Selection {
        let mut sel = Selection::default();
        for f in FORMATS {
            for e in thumbnail_extensions(f) {
                if !sel.thumbnails.contains(&e) {
                    sel.thumbnails.push(e);
                }
                if !sel.open_with.contains(&e) {
                    sel.open_with.push(e);
                }
            }
        }
        sel
    }
}

/// A registry value's data.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Data {
    /// `REG_SZ`.
    String(String),
    /// `REG_DWORD`.
    Dword(u32),
    /// `REG_NONE` with no bytes, the form `OpenWithProgids` entries take.
    Empty,
}

/// Sets one value, creating its key as needed.  Keys are relative to
/// `HKEY_CURRENT_USER`; an empty `name` is the key's default value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Write {
    pub key: String,
    pub name: String,
    pub data: Data,
}

/// One step of unregistering, relative to `HKEY_CURRENT_USER`.  Steps run
/// in order, so a key's values go before the key itself is tested for
/// emptiness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Removal {
    /// Deletes a key Slerp owns, with everything under it.
    Tree(String),
    /// Deletes a value when it still holds `equals` (any data when `None`),
    /// so a handler another program registered since is left alone.
    Value { key: String, name: String, equals: Option<String> },
    /// Deletes a key when nothing is left in it, so keys Slerp created
    /// for its own values don't linger, while shared ones stay.
    KeyIfEmpty(String),
}

/// The key naming an extension's thumbnail handler.
pub fn handler_key(ext: &str) -> String {
    format!(r"{CLASSES}\.{ext}\ShellEx\{THUMBNAIL_HANDLER_KEY}")
}

/// The registry values that register Slerp for `sel`.  `dll` is the full
/// path of `slerp_shell.dll`; `viewer` the program that opens files,
/// usually `slerpw.exe` beside it, which is run as `"<viewer>" view "%1"`.
pub fn writes(dll: &str, viewer: &str, sel: &Selection) -> Vec<Write> {
    let mut out = Vec::new();
    let mut set = |key: String, name: &str, data: Data| out.push(Write { key, name: name.to_owned(), data });
    let text = |s: &str| Data::String(s.to_owned());

    // 1. The COM classes, both served by the DLL.
    for (id, name) in [(THUMBNAIL_CLSID, "Slerp thumbnail handler"), (ISOLATED_CLSID, "Slerp PNG heightmaps")] {
        let clsid = format!(r"{CLASSES}\CLSID\{id}");
        set(clsid.clone(), "", text(name));
        set(format!(r"{clsid}\InprocServer32"), "", text(dll));
        set(format!(r"{clsid}\InprocServer32"), "ThreadingModel", text("Apartment"));
        if id == THUMBNAIL_CLSID {
            set(clsid, "DisableProcessIsolation", Data::Dword(1));
        }
    }

    // 2. The ProgIDs behind "Open with", one per format.  Thumbnails come
    //    from the extensions' own keys, which Explorer still reads when
    //    Slerp is made the default program.
    for (id, description) in prog_ids() {
        let prog = format!(r"{CLASSES}\{id}");
        set(prog.clone(), "", text(description));
        set(prog.clone(), "FriendlyTypeName", text(description));
        // No badge on thumbnails: without it Explorer stamps the associated
        // program's icon in the corner, a blank window for these types.
        set(prog.clone(), "TypeOverlay", text(""));
        set(format!(r"{prog}\Application"), "ApplicationName", text("Slerp"));
        set(format!(r"{prog}\shell\open"), "FriendlyAppName", text("Slerp"));
        set(format!(r"{prog}\shell\open\command"), "", Data::String(format!("\"{viewer}\" view \"%1\"")));
    }
    // "Open with" names a program by its FriendlyAppName here when the
    // executable carries no version information.
    if let Some(exe) = file_name(viewer) {
        set(format!(r"{CLASSES}\Applications\{exe}"), "FriendlyAppName", text("Slerp"));
    }

    // 3. Each extension: the thumbnail handler, and the "Open with" entry.
    for ext in &sel.thumbnails {
        set(handler_key(ext), "", text(handler_for(ext)));
    }
    for ext in &sel.open_with {
        set(format!(r"{CLASSES}\.{ext}\OpenWithProgids"), &prog_id(ext), Data::Empty);
    }

    // 4. Settings > Default apps: Slerp's capabilities and the types it
    //    can be chosen for.
    set(CAPABILITIES.into(), "ApplicationName", text(APP_NAME));
    set(CAPABILITIES.into(), "ApplicationDescription", text("Thumbnails and a viewer for game and 3D asset files"));
    for ext in &sel.open_with {
        set(format!(r"{CAPABILITIES}\FileAssociations"), &format!(".{ext}"), Data::String(prog_id(ext)));
    }
    set(REGISTERED_APPLICATIONS.into(), APP_NAME, text(CAPABILITIES));
    out
}

/// The "Open with" entries of Slerp 0.2.1 and earlier, whose one ProgID gives
/// way to the format's own: two entries would offer Slerp twice.
pub fn old_entries(sel: &Selection) -> Vec<Removal> {
    let replaced = sel.open_with.iter().filter(|e| prog_id(e) != PROG_ID);
    replaced
        .map(|ext| Removal::Value {
            key: format!(r"{CLASSES}\.{ext}\OpenWithProgids"),
            name: PROG_ID.into(),
            equals: None,
        })
        .collect()
}

/// The steps that undo `writes` for `sel`'s extensions (and, with
/// `everything`, the classes, ProgID and capabilities too).  Handlers
/// another program put back since are left alone.
pub fn removals(viewer: &str, sel: &Selection, everything: bool) -> Vec<Removal> {
    let mut out = Vec::new();
    for ext in &sel.thumbnails {
        let handler = handler_key(ext);
        for id in [THUMBNAIL_CLSID, ISOLATED_CLSID] {
            out.push(Removal::Value { key: handler.clone(), name: String::new(), equals: Some(id.into()) });
        }
        out.push(Removal::KeyIfEmpty(handler));
        out.push(Removal::KeyIfEmpty(format!(r"{CLASSES}\.{ext}\ShellEx")));
        out.push(Removal::KeyIfEmpty(format!(r"{CLASSES}\.{ext}")));
    }
    for ext in &sel.open_with {
        let open_with = format!(r"{CLASSES}\.{ext}\OpenWithProgids");
        for name in [prog_id(ext), PROG_ID.to_owned()] {
            out.push(Removal::Value { key: open_with.clone(), name, equals: None });
        }
        out.push(Removal::KeyIfEmpty(open_with));
        out.push(Removal::Value {
            key: format!(r"{CAPABILITIES}\FileAssociations"),
            name: format!(".{ext}"),
            equals: None,
        });
        out.push(Removal::KeyIfEmpty(format!(r"{CLASSES}\.{ext}")));
    }
    if everything {
        if let Some(exe) = file_name(viewer) {
            let app = format!(r"{CLASSES}\Applications\{exe}");
            out.push(Removal::Value { key: app.clone(), name: "FriendlyAppName".into(), equals: None });
            out.push(Removal::KeyIfEmpty(app));
        }
        for (id, _) in prog_ids() {
            out.push(Removal::Tree(format!(r"{CLASSES}\{id}")));
        }
        out.push(Removal::Tree(format!(r"{CLASSES}\CLSID\{THUMBNAIL_CLSID}")));
        out.push(Removal::Tree(format!(r"{CLASSES}\CLSID\{ISOLATED_CLSID}")));
        out.push(Removal::Value { key: REGISTERED_APPLICATIONS.into(), name: APP_NAME.into(), equals: None });
        out.push(Removal::Tree(CAPABILITIES.into()));
        out.push(Removal::KeyIfEmpty(r"Software\Slerp".into()));
    }
    out
}

/// The class that makes thumbnails for `ext`.
pub fn handler_for(ext: &str) -> &'static str {
    if ext == "png" { ISOLATED_CLSID } else { THUMBNAIL_CLSID }
}

/// The last component of a Windows path.
fn file_name(path: &str) -> Option<&str> {
    path.rsplit(['\\', '/']).next().filter(|s| !s.is_empty())
}

/// The record's name for a value: its key and name joined by `|`.
pub fn value_id(key: &str, name: &str) -> String {
    format!("{key}|{name}")
}

//endregion

/*┌─────────────────╮
| Windows         |
└─────────────────╯*/
//region Windows

#[cfg(windows)]
pub use self::windows_impl::*;

#[cfg(windows)]
mod windows_impl {
    use super::*;
    use crate::{Record, Report, Status};
    use std::os::windows::process::CommandExt;
    use std::path::{Path, PathBuf};
    use windows::Win32::UI::Shell::{
        ASSOCF_INIT_IGNOREUNKNOWN, ASSOCSTR_FRIENDLYAPPNAME, AssocQueryStringW, SHCNE_ASSOCCHANGED, SHCNF_IDLIST,
        SHChangeNotify,
    };
    use windows::core::{HSTRING, PWSTR};
    use windows_registry::{CLASSES_ROOT, CURRENT_USER, Type};

    /// Where Slerp is installed: the thumbnail handler DLL and the viewer's
    /// launcher.
    #[derive(Clone, Debug)]
    pub struct Install {
        pub dll: PathBuf,
        pub viewer: PathBuf,
    }

    impl Install {
        /// The files beside the running program (`slerp.exe` and the DLL
        /// live together).
        pub fn beside_this_program() -> Install {
            let exe = std::env::current_exe().unwrap_or_default();
            Install::beside(&exe.with_file_name("slerp_shell.dll"))
        }

        /// The files beside the handler DLL at `dll`: the windowless
        /// launcher `slerpw.exe` when present, else `slerp.exe`.
        pub fn beside(dll: &Path) -> Install {
            let dir = dll.parent().unwrap_or(Path::new("."));
            let launcher = dir.join("slerpw.exe");
            let viewer = if launcher.is_file() { launcher } else { dir.join("slerp.exe") };
            Install { dll: dll.to_path_buf(), viewer }
        }
    }

    /// Registers what `choices` ask for and unregisters the rest, recording
    /// other programs' handlers it replaces.
    pub fn apply(install: &Install, choices: &mut Choices, record: &mut Record, dry_run: bool) -> Report {
        let mut report = Report::default();
        let (dll, viewer) = (install.dll.to_string_lossy(), install.viewer.to_string_lossy());
        let sel = Selection::from_choices(choices);
        let all = Selection::everything();

        // 1. Extensions no longer wanted: Slerp's handler and "Open with"
        //    entry go, and a handler Slerp replaced comes back.
        let gone = Selection {
            thumbnails: all.thumbnails.iter().copied().filter(|e| !sel.thumbnails.contains(e)).collect(),
            open_with: all.open_with.iter().copied().filter(|e| !sel.open_with.contains(e)).collect(),
        };
        for ext in &gone.thumbnails {
            let id = value_id(&handler_key(ext), "");
            if read_string(&handler_key(ext), "").is_some_and(|v| is_ours(&v)) {
                report.change(format!(".{ext}: Slerp's thumbnails off"));
            }
            if !dry_run && let Some(previous) = record.registry.remove(&id).flatten() {
                apply_removals(&removals(&viewer, &Selection { thumbnails: vec![ext], open_with: Vec::new() }, false));
                let _ =
                    apply_write(&Write { key: handler_key(ext), name: String::new(), data: Data::String(previous) });
            }
        }
        if !dry_run {
            apply_removals(&removals(&viewer, &gone, false));
        }

        // 2. Wanted extensions: note any other program's handler first.
        for ext in &sel.thumbnails {
            let key = handler_key(ext);
            let now = read_string(&key, "");
            if !now.as_deref().is_some_and(is_ours) {
                report.change(format!(".{ext}: Slerp's thumbnails on"));
                if !dry_run {
                    record.registry.entry(value_id(&key, "")).or_insert(now);
                }
            }
        }
        if !dry_run {
            apply_removals(&old_entries(&sel));
            for w in writes(&dll, &viewer, &sel) {
                if let Err(e) = apply_write(&w) {
                    report.note(format!("couldn't write {}\\{}: {e}", w.key, w.name));
                }
            }
            notify();
        }
        report.note(format!(
            "{} extensions have Slerp's thumbnails, {} offer Slerp in \"Open with\".",
            sel.thumbnails.len(),
            sel.open_with.len()
        ));
        if FORMATS.iter().any(|f| choices.open_by_default(f)) {
            report.note(
                "To open files in Slerp by default, choose it for each type in Settings > Apps > Default apps > Slerp.  Windows does not let programs change this.",
            );
        }
        report
    }

    /// Unregisters everything and puts back the handlers Slerp replaced.
    pub fn reset(install: &Install, record: &mut Record, dry_run: bool) -> Report {
        let mut report = Report::default();
        report.change("unregistered Slerp's thumbnail handler, \"Open with\" entries and capabilities");
        if dry_run {
            return report;
        }
        apply_removals(&removals(&install.viewer.to_string_lossy(), &Selection::everything(), true));
        for (id, previous) in std::mem::take(&mut record.registry) {
            let Some((key, name)) = id.split_once('|') else { continue };
            if let Some(data) = previous {
                report.change(format!("restored {key}"));
                let _ = apply_write(&Write { key: key.into(), name: name.into(), data: Data::String(data) });
            }
        }
        notify();
        report
    }

    /// What handles each format's first extension now.
    pub fn status(_install: &Install, choices: &Choices) -> Vec<Status> {
        FORMATS
            .iter()
            .map(|f| {
                let thumbnails_by = thumbnail_extensions(f).first().and_then(|e| thumbnailer(e, choices.thumbnails(f)));
                let opens_with = thumbnail_extensions(f).first().and_then(|e| default_program(e));
                Status {
                    format: f,
                    thumbnails: choices.thumbnails(f),
                    open_by_default: choices.open_by_default(f),
                    replace_kde_previews: false,
                    kde_rivals: Vec::new(),
                    thumbnails_by,
                    opens_with,
                    notes: Vec::new(),
                }
            })
            .collect()
    }

    /// What makes the thumbnails of a format with the extension `.ext`, where
    /// Explorer looks: the extension, its system file association, then its
    /// perceived type's.  `wanted` is whether Slerp makes the format's: its
    /// handler leaves the others to Windows (ordinary PNGs) or their icon.
    fn thumbnailer(ext: &str, wanted: bool) -> Option<String> {
        let handler = |key: &str| {
            let clsid = read_root_string(&format!(r"{key}\ShellEx\{THUMBNAIL_HANDLER_KEY}"), "")?;
            (!clsid.is_empty()).then_some(clsid)
        };
        let system = || {
            handler(&format!(r"SystemFileAssociations\.{ext}")).or_else(|| {
                let perceived = read_root_string(&format!(".{ext}"), "PerceivedType")?;
                handler(&format!(r"SystemFileAssociations\{perceived}"))
            })
        };
        let clsid = match handler(&format!(".{ext}")) {
            Some(clsid) if is_ours(&clsid) && wanted => return Some("Slerp".into()),
            Some(clsid) if is_ours(&clsid) && ext != "png" => return None,
            Some(clsid) if !is_ours(&clsid) => clsid,
            _ => system()?,
        };
        // Windows' own handlers are DLLs in its folder, with technical names.
        let server = read_root_string(&format!(r"CLSID\{clsid}\InprocServer32"), "").unwrap_or_default();
        let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase();
        let server = server.trim_matches('"').to_lowercase().replace("%systemroot%", &windows);
        if server.starts_with(&windows) {
            return Some("Windows".into());
        }
        let name = read_root_string(&format!(r"CLSID\{clsid}"), "").filter(|n| !n.is_empty() && !n.starts_with('@'));
        Some(name.unwrap_or_else(|| "another program".into()))
    }

    /// The name of the program that opens `.ext` on a double-click, as Windows
    /// shows it, or `None` when Windows asks which to use.
    fn default_program(ext: &str) -> Option<String> {
        let mut name = [0u16; 512];
        let mut len = name.len() as u32;
        // SAFETY: the buffer is valid for `len` characters, and the strings
        // outlive the call.
        let result = unsafe {
            AssocQueryStringW(
                ASSOCF_INIT_IGNOREUNKNOWN,
                ASSOCSTR_FRIENDLYAPPNAME,
                &HSTRING::from(format!(".{ext}")),
                None,
                Some(PWSTR(name.as_mut_ptr())),
                &mut len,
            )
        };
        result.ok().ok()?;
        let name: Vec<u16> = name.into_iter().take_while(|c| *c != 0).collect();
        Some(String::from_utf16_lossy(&name)).filter(|n| !n.is_empty())
    }

    /// Opens Settings > Default apps on Slerp's page.  The address is quoted
    /// because Explorer splits its arguments at `=`, and then opens the
    /// Documents folder instead.
    pub fn open_default_apps_settings() {
        let _ = std::process::Command::new("explorer.exe")
            .raw_arg(format!("\"ms-settings:defaultapps?registeredAppUser={APP_NAME}\""))
            .spawn();
    }

    /// Whether Slerp's thumbnail handler is registered for this user.
    pub fn is_registered() -> bool {
        CURRENT_USER.open(format!(r"{CLASSES}\CLSID\{THUMBNAIL_CLSID}")).is_ok()
    }

    fn is_ours(clsid: &str) -> bool {
        clsid.eq_ignore_ascii_case(THUMBNAIL_CLSID) || clsid.eq_ignore_ascii_case(ISOLATED_CLSID)
    }

    fn read_string(key: &str, name: &str) -> Option<String> {
        CURRENT_USER.open(key).ok()?.get_string(name).ok()
    }

    fn read_root_string(key: &str, name: &str) -> Option<String> {
        CLASSES_ROOT.open(key).ok()?.get_string(name).ok()
    }

    fn notify() {
        // SAFETY: SHCNE_ASSOCCHANGED takes no item lists.
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED, SHCNF_IDLIST, None, None) };
    }

    fn apply_write(w: &Write) -> windows::core::Result<()> {
        let key = CURRENT_USER.create(&w.key)?;
        match &w.data {
            Data::String(s) => key.set_string(&w.name, s),
            Data::Dword(v) => key.set_u32(&w.name, *v),
            Data::Empty => key.set_bytes(&w.name, Type::Other(0), &[]),
        }
    }

    /// Runs removal steps, ignoring keys and values that are already gone.
    fn apply_removals(steps: &[Removal]) {
        for step in steps {
            let _ = apply_removal(step);
        }
    }

    fn apply_removal(step: &Removal) -> windows::core::Result<()> {
        match step {
            Removal::Tree(path) => {
                if CURRENT_USER.open(path).is_ok() {
                    CURRENT_USER.remove_tree(path)?;
                }
            }
            Removal::Value { key, name, equals } => {
                let Ok(k) = CURRENT_USER.options().read().write().open(key) else { return Ok(()) };
                let matches = match equals {
                    Some(want) => k.get_string(name).is_ok_and(|have| have.eq_ignore_ascii_case(want)),
                    None => k.get_type(name).is_ok(),
                };
                if matches {
                    k.remove_value(name)?;
                }
            }
            Removal::KeyIfEmpty(path) => {
                let Ok(k) = CURRENT_USER.open(path) else { return Ok(()) };
                let empty = k.keys()?.next().is_none() && k.values()?.next().is_none();
                drop(k);
                if empty {
                    CURRENT_USER.remove_tree(path)?;
                }
            }
        }
        Ok(())
    }

    /// Registers Slerp with the user's saved choices: what `slerp.exe
    /// register` and `regsvr32` do.
    pub fn register(install: &Install) -> Result<Report, String> {
        let ctx = crate::Context { install: install.clone(), ..crate::Context::system()? };
        let mut choices = ctx.load_choices();
        crate::apply(&ctx, &mut choices, false)
    }

    /// Undoes everything: what `slerp.exe unregister` and `regsvr32 /u` do.
    pub fn unregister(install: &Install) -> Result<Report, String> {
        let ctx = crate::Context { install: install.clone(), ..crate::Context::system()? };
        crate::reset(&ctx, false)
    }
}

//endregion

#[cfg(test)]
mod tests {
    use super::*;

    const DLL: &str = r"C:\Tools\Slerp\slerp_shell.dll";
    const VIEWER: &str = r"C:\Tools\Slerp\slerpw.exe";

    #[test]
    fn the_defaults_register_every_thumbnail_extension_and_open_with() {
        let sel = Selection::from_choices(&Choices::default());
        let writes = writes(DLL, VIEWER, &sel);
        // The last few are pictures only Windows has no thumbnails for.
        for ext in [
            "glb", "ktx2", "dds", "png", "fbx", "wad", "pk3", "fits", "xnb", "dna", "3dm", "bsp", "map", "psd", "exr",
            "tga", "kra",
        ] {
            let registered = writes.iter().any(|w| w.key == handler_key(ext));
            // .map is confirmed by content only, never claimed by name.
            assert_eq!(registered, ext != "map", "{ext}");
        }
        assert_eq!(handler_for("png"), ISOLATED_CLSID);
        // Ordinary pictures are offered in "Open with" but keep Windows'
        // thumbnails; CorelDRAW and Visio get thumbnails, not "Open with".
        assert!(!sel.thumbnails.contains(&"gif") && sel.open_with.contains(&"gif"));
        assert!(sel.thumbnails.contains(&"vsdx") && !sel.open_with.contains(&"vsdx"));
        // Paint opens metafiles and Photo Gallery JPEG XR.  Offering another
        // program makes Windows forget those defaults, so Slerp isn't offered.
        for ext in ["wmf", "wmz", "emf", "jxr", "wdp"] {
            assert!(!sel.open_with.contains(&ext), "{ext}");
        }
        assert!(WITHOUT_AN_APP.iter().all(|e| sel.open_with.contains(e)));
        assert!(!sel.thumbnails.iter().chain(&sel.open_with).any(|e| e.contains('.')));
        let open = r"Software\Classes\.glb\OpenWithProgids";
        assert!(writes.iter().any(|w| w.key == open && w.name == "Slerp.glb" && w.data == Data::Empty));
        assert!(writes.iter().any(|w| w.key == r"Software\RegisteredApplications" && w.name == APP_NAME));
    }

    #[test]
    fn choices_change_the_selection() {
        let mut c = Choices::default();
        c.set_thumbnails(slerp_formats::by_id("glb").unwrap(), false);
        c.set_thumbnails(slerp_formats::by_id("gif").unwrap(), true);
        c.set_thumbnails(slerp_formats::by_id("png-16bit").unwrap(), false);
        assert!(Selection::from_choices(&c).thumbnails.contains(&"png"), "named heightmaps are still on");
        c.set_thumbnails(slerp_formats::by_id("heightmap").unwrap(), false);
        let sel = Selection::from_choices(&c);
        assert!(
            !sel.thumbnails.contains(&"glb") && sel.thumbnails.contains(&"gif") && !sel.thumbnails.contains(&"png")
        );
        assert!(sel.open_with.contains(&"glb"));
    }

    #[test]
    fn classes_point_at_the_dll_in_an_apartment_and_only_one_leaves_isolation() {
        let writes = writes(DLL, VIEWER, &Selection::default());
        let value =
            |key: &str, name: &str| writes.iter().find(|w| w.key == key && w.name == name).map(|w| w.data.clone());
        for id in [THUMBNAIL_CLSID, ISOLATED_CLSID] {
            let server = format!(r"Software\Classes\CLSID\{id}\InprocServer32");
            assert_eq!(value(&server, ""), Some(Data::String(DLL.into())));
            assert_eq!(value(&server, "ThreadingModel"), Some(Data::String("Apartment".into())));
        }
        let isolation = |id: &str| value(&format!(r"Software\Classes\CLSID\{id}"), "DisableProcessIsolation");
        assert_eq!(isolation(THUMBNAIL_CLSID), Some(Data::Dword(1)));
        assert_eq!(isolation(ISOLATED_CLSID), None);
        let command = writes.iter().find(|w| w.key.ends_with(r"shell\open\command")).unwrap();
        assert_eq!(command.data, Data::String(format!("\"{VIEWER}\" view \"%1\"")));
        assert!(writes.iter().any(|w| w.key == r"Software\Classes\Applications\slerpw.exe"));
    }

    #[test]
    fn each_format_has_a_type_name_and_old_entries_go() {
        assert_eq!((prog_id("glb"), prog_id("psd")), ("Slerp.glb".into(), "Slerp.psd".into()));
        // Two formats share .art, so its name stays general.
        assert_eq!(prog_id("art"), PROG_ID);
        let mut ids = std::collections::HashSet::new();
        for (id, name) in prog_ids() {
            // Windows allows 39 letters, digits and periods.
            assert!(id.len() <= 39 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '.'), "{id}");
            assert!(!name.is_empty() && ids.insert(id.clone()), "{id}");
        }
        let sel = Selection { thumbnails: Vec::new(), open_with: vec!["glb", "art"] };
        let writes = writes(DLL, VIEWER, &sel);
        let name = writes.iter().find(|w| w.key == r"Software\Classes\Slerp.glb" && w.name == "FriendlyTypeName");
        assert_eq!(name.unwrap().data, Data::String(slerp_formats::by_id("glb").unwrap().name.into()));
        let glb = r"Software\Classes\.glb\OpenWithProgids";
        let old = Removal::Value { key: glb.into(), name: PROG_ID.into(), equals: None };
        assert_eq!(old_entries(&sel), [old]);
    }

    #[test]
    fn removals_undo_every_key_written() {
        let all = Selection::everything();
        let removals = removals(VIEWER, &all, true);
        for w in writes(DLL, VIEWER, &all) {
            let undone = removals.iter().any(|r| match r {
                Removal::Tree(path) => w.key == *path || w.key.starts_with(&format!(r"{path}\")),
                Removal::Value { key, name, .. } => *key == w.key && *name == w.name,
                Removal::KeyIfEmpty(_) => false,
            });
            assert!(undone, "{w:?} is never removed");
        }
        // Shared extension keys are only removed when empty, never as trees.
        assert!(!removals.iter().any(|r| matches!(r, Removal::Tree(p) if p.contains(r"Classes\."))));
    }
}
