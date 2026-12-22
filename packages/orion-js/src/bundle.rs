use std::path::{Path, PathBuf};

use orion_core::{CSS_CONTRACT, Ui};
use serde_json::Value as Json;

use crate::error::Error;
use crate::host::HostSchema;
use crate::log::LogSink;
use crate::messages;
use crate::sandbox::{Permission, Permissions};
use crate::ui_runtime::UiRuntime;

const MANIFEST: &str = "orion.json";
const DEFAULT_ENTRY: &str = "app.js";
const FIELD_PERMISSIONS: &str = "permissions";
const FIELD_HOST: &str = "host";

const DEFAULT_WEIGHT: u16 = 400;

/// A font file of the bundle and what the CSS calls it.
pub struct BundleFont {
    pub bytes: Vec<u8>,
    pub family: String,
    pub weight: u16,
}

pub struct Bundle {
    pub dir: PathBuf,
    pub entry: String,
    pub source: String,
    pub fonts: Vec<BundleFont>,
    pub diagnostics: Vec<String>,
    pub contract: u64,
    /// What the UI asks for in `orion.json`; the host decides what to grant.
    pub permissions: Permissions,
    /// The host API range the UI was built against (`"host": "^1.2.0"`).
    pub host_api: Option<String>,
}

fn read_text(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|e| Error::Bundle(messages::unreadable(path, e)))
}

fn diagnostic_lines(manifest: &Json) -> Vec<String> {
    manifest["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Json::as_str)
        .flat_map(str::lines)
        .map(str::to_owned)
        .collect()
}

/// An entry is a file name, or an object that also names its family and weight (contract 3).
fn read_font(dist: &Path, entry: &Json) -> Result<BundleFont, Error> {
    let file = entry.as_str().or(entry["file"].as_str());
    let path = dist.join(file.unwrap_or_default());
    let weight = entry["weight"].as_u64().and_then(|w| w.try_into().ok());
    Ok(BundleFont {
        bytes: std::fs::read(&path).map_err(|e| Error::Bundle(messages::unreadable(&path, e)))?,
        family: entry["family"].as_str().unwrap_or_default().to_owned(),
        weight: weight.unwrap_or(DEFAULT_WEIGHT),
    })
}

fn requested_permissions(manifest: &Json) -> Result<Permissions, Error> {
    manifest[FIELD_PERMISSIONS]
        .as_array()
        .into_iter()
        .flatten()
        .try_fold(Permissions::default(), |set, name| {
            let name = name.as_str().unwrap_or_default();
            Permission::parse(name)
                .map(|p| set.with(p))
                .ok_or_else(|| Error::Bundle(messages::unknown_permission(name)))
        })
}

impl Bundle {
    pub fn read(dist: &Path) -> Result<Self, Error> {
        let manifest: Json = serde_json::from_str(&read_text(&dist.join(MANIFEST))?)
            .map_err(|e| Error::Bundle(messages::bad_manifest(e)))?;
        let contract = manifest["contract"].as_u64().unwrap_or_default();
        if contract > u64::from(CSS_CONTRACT) {
            return Err(Error::Bundle(messages::newer_contract(
                contract,
                CSS_CONTRACT,
            )));
        }
        let fonts = manifest["fonts"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|entry| read_font(dist, entry))
            .collect::<Result<_, _>>()?;
        let entry = manifest["entry"]
            .as_str()
            .unwrap_or(DEFAULT_ENTRY)
            .to_owned();
        let source = read_text(&dist.join(&entry))?;
        Ok(Self {
            dir: dist.to_owned(),
            entry,
            source,
            fonts,
            diagnostics: diagnostic_lines(&manifest),
            contract,
            permissions: requested_permissions(&manifest)?,
            host_api: manifest[FIELD_HOST].as_str().map(str::to_owned),
        })
    }

    /// Checks the UI's host API range against the version the host schema declares.
    pub fn check_host(&self, schema: &HostSchema) -> Result<(), Error> {
        let Some(wanted) = &self.host_api else {
            return Ok(());
        };
        let found = schema
            .api
            .ok_or_else(|| Error::Bundle(messages::host_api_missing(wanted)))?;
        if found.satisfies(wanted).map_err(Error::Bundle)? {
            Ok(())
        } else {
            Err(Error::Bundle(messages::host_api_mismatch(wanted, found)))
        }
    }

    pub fn ui(&self) -> Result<Ui, Error> {
        let mut ui = Ui::new();
        for font in &self.fonts {
            ui.add_font_face(&font.bytes, &font.family, font.weight)?;
        }
        Ok(ui)
    }

    pub fn runtime(&self, log: LogSink) -> Result<UiRuntime, Error> {
        let mut runtime = UiRuntime::new(self.ui()?, log)?;
        runtime.set_image_folder(&self.dir);
        Ok(runtime)
    }
}
