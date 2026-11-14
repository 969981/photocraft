//! File › Automate › Lens Correction…, laid out like the reference application's dialog (#13981):
//! the sections Source Files, Destination Folder, Lens Correction Profile and Correction Options,
//! top to bottom, with the reference captions and the Edge entries in the reference order.
//!
//! The rows are the command's params, so OK, `ui.dialog.set` and `ui.dialog.confirm` work as for every form. Source
//! Files (#13979) is the row of [`lens_batch_sources`](super::lens_batch_sources): its list is the command's `input`.

use std::path::{Path, PathBuf};

use craft::ui::patterns::form_dialogs::{DialogFields, FieldValue, Param, ParamKind, ParamResult};
use serde_json::{Map, Value, json};

use super::lens_batch_sources;

use crate::PhotocraftApp;
use craft::ui::runtime::env::Label;
use craft::ui::runtime::requests::PathKind;

pub(crate) const COMMAND: &str = photocraft_engine::lens_cmds::LENS_BATCH;

const FORMATS: [(&str, &str); 4] = [("jpg", "JPG"), ("png", "PNG"), ("psd", "PSD"), ("tiff", "TIFF")];
const PROFILES: [(&str, &str); 3] = [("auto", "Auto"), ("generic", "Generic"), ("none", "None")];
const EDGES: [(&str, &str); 4] = [("edgeExtension", "Edge Extension"), ("transparency", "Transparency"), ("black", "Black Color"), ("white", "White Color")];

/// Choice options whose labels are `tl!` literals here.
fn opts(list: &[(&'static str, &'static str)]) -> Vec<(String, Label)> {
    list.iter().map(|(id, label)| ((*id).to_owned(), Label::from(tl!(label)))).collect()
}

/// Whether Source Files listed a file when [`derive`] last looked.
const HAD_SOURCES: &str = "hadSources";

/// The rows of the dialog. The destination starts empty (#13982). They open with the reference defaults (#13980): Chromatic
/// Aberration and Vignette off, File Type PSD; the command's own defaults for scripts and the CLI are unchanged. Correction Options lists the corrections, then scaling and
/// the edge fill, as the reference's left and right columns read.
pub(crate) fn rows(app: &PhotocraftApp) -> Vec<Param> {
    vec![
        Param::section(tl!("Source Files")),
        lens_batch_sources::row(!app.session.documents().is_empty()),
        Param::section(tl!("Destination Folder")),
        Param::new("format", tl!("File Type"), ParamKind::choice(opts(&FORMATS), Some("psd".into()))),
        Param::new("output", tl!("Output"), ParamKind::text("")).browse(PathKind::Folder),
        Param::section(tl!("Lens Correction Profile")),
        Param::new("profile", tl!("Profile"), ParamKind::choice(opts(&PROFILES), Some("auto".into()))),
        Param::section(tl!("Correction Options")),
        Param::new("correctDistortion", tl!("Geometric Distortion"), ParamKind::bool(true)),
        Param::new("correctCA", tl!("Chromatic Aberration"), ParamKind::bool(false)),
        Param::new("correctVignette", tl!("Vignette"), ParamKind::bool(false)),
        Param::new("autoScale", tl!("Auto Scale Image"), ParamKind::bool(true)),
        Param::new("edge", tl!("Edge"), ParamKind::choice(opts(&EDGES), Some("transparency".into()))),
    ]
}

/// Before each pass, OK and automation write: the first file added to an empty Source Files list (Browse…, Folder,
/// Add Open Files, a list set through `ui.dialog.set`) sets an empty destination to `results` in that file's folder, as
/// in the reference dialog, so an OK right after a script set the list sends it. A destination already set (Choose…,
/// typed, or set through `ui.dialog.set`) is kept.
pub(crate) fn derive(fields: &mut DialogFields) {
    let first = fields.list("input").and_then(|list| {
        list.iter().find_map(|v| match v {
            FieldValue::Text(path) => Some(PathBuf::from(path)),
            _ => None,
        })
    });
    if fields.bool(HAD_SOURCES) != Some(true)
        && fields.text("output").is_none_or(str::is_empty)
        && let Some(results) = first.as_deref().and_then(Path::parent).map(|dir| dir.join("results"))
    {
        fields.set("output", results.to_string_lossy().into_owned());
    }
    if fields.bool(HAD_SOURCES) != Some(first.is_some()) {
        fields.set(HAD_SOURCES, first.is_some());
    }
}

/// Why OK is greyed, as in the reference application (#13986): no source file, or no profile (Match Best Profile off
/// and no profile file: today `profile` `none`). The corrections do not count. Folder mode lists the folder's images,
/// so a folder without images lists nothing and counts as no source.
pub(crate) fn missing(fields: &DialogFields) -> Option<&'static str> {
    if fields.list(lens_batch_sources::INPUT).is_none_or(|list| list.is_empty()) {
        Some(tl!("Lens Correction needs at least one source file"))
    } else if matches!(fields.text("profile").unwrap_or("none"), "none" | "") {
        Some(tl!("Lens Correction needs a lens profile: auto or generic"))
    } else {
        None
    }
}

/// The `ParamFamily::check` of the dialog: `ui.dialog.confirm` refuses what the greyed OK does.
pub(crate) fn check(_app: &mut PhotocraftApp, result: &ParamResult) -> Result<(), Label> {
    missing(&result.fields).map_or(Ok(()), |why| Err(Label::from(why)))
}

/// Source Files as the command's `input`: the listed paths in list order, in both modes. What Use, the selection and
/// [`derive`] keep is not sent.
pub(crate) fn command_params(map: &mut Map<String, Value>) {
    map.remove(HAD_SOURCES);
    map.remove(lens_batch_sources::USE);
    map.remove(lens_batch_sources::SELECTED);
    if !map.get(lens_batch_sources::INPUT).is_some_and(Value::is_array) {
        map.insert(lens_batch_sources::INPUT.into(), json!([]));
    }
}

#[cfg(test)]
#[path = "lens_batch_layout_tests.rs"]
mod lens_batch_layout_tests;

#[cfg(test)]
#[path = "lens_batch_defaults_tests.rs"]
mod lens_batch_defaults_tests;

#[cfg(test)]
#[path = "lens_batch_source_tests.rs"]
mod lens_batch_source_tests;

#[cfg(test)]
#[path = "lens_batch_destination_tests.rs"]
mod lens_batch_destination_tests;

#[cfg(test)]
#[path = "lens_batch_ok_state_tests.rs"]
mod lens_batch_ok_state_tests;
