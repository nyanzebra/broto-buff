//! Reading a directory of specifications and writing the generated Rust.

use std::{
    collections::HashSet,
    fs::{create_dir_all, read_dir, read_to_string, remove_dir, remove_dir_all, remove_file, write},
    io::{Error, ErrorKind, Result},
    path::{Path, PathBuf},
    process::Command,
};

use walkdir::WalkDir;

use super::*;

/// The name of the optional file of a version folder that configures its top-level protocol.
const FOLDER_SPEC: &str = "mod";

/// Options for [`generate_with`].
#[derive(Debug, Clone)]
pub struct Options {
    /// Whether to generate `version.rs`, with a `Version` enum that has a variant for each file
    /// or folder of the input directory, and `pub use version::*` in `mod.rs`.
    /// Turn it off for a directory of protocols that are not versions of one another.
    pub version: bool,
    /// Derives of the `Version` enum, added to `broto::Encode` and `broto::Decode`.
    pub version_derive: Vec<String>,
    /// A file to write all the modules to, inlined (`pub mod v1 { pub mod account { .. } }`),
    /// so that it can be `include!`d. This is for generating into `OUT_DIR`:
    /// `include!(concat!(env!("OUT_DIR"), "/generated.rs"));`
    pub inline: Option<PathBuf>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            version: true,
            version_derive: vec![],
            inline: None,
        }
    }
}

impl Options {
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets whether `version.rs` is generated.
    pub fn version(mut self, version: bool) -> Self {
        self.version = version;
        self
    }

    /// Sets the derives of the `Version` enum, e.g. `["Clone", "Debug", "PartialEq"]`.
    pub fn version_derive<S: Into<String>>(mut self, derive: impl IntoIterator<Item = S>) -> Self {
        self.version_derive = derive.into_iter().map(Into::into).collect();
        self
    }

    /// Also writes all the modules, inlined, to `path`.
    pub fn inline(mut self, path: impl Into<PathBuf>) -> Self {
        self.inline = Some(path.into());
        self
    }
}

/// Generates Rust for every specification in `input_dir` into `output_dir`.
/// See [`generate_with`].
pub fn generate<P>(
    parse: P,
    input_dir: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    ext_filter: &str,
) -> Result<()>
where
    P: Parse,
    P::Error: std::error::Error,
{
    generate_with(parse, input_dir, output_dir, ext_filter, &Options::default())
}

/// Generates Rust for every specification in `input_dir` into `output_dir`.
///
/// A file is a version of its own, and so is a folder of files, which become its modules.
/// Nothing is written unless every specification is valid, and a file is only written when its
/// content changed, so that its modification time stays put otherwise.
/// It prints `cargo:rerun-if-changed` for `input_dir`.
pub fn generate_with<P>(
    parse: P,
    input_dir: impl AsRef<Path>,
    output_dir: impl AsRef<Path>,
    ext_filter: &str,
    options: &Options,
) -> Result<()>
where
    P: Parse,
    P::Error: std::error::Error,
{
    let input_dir = input_dir.as_ref();
    let output_dir = output_dir.as_ref();

    if !input_dir.is_dir() {
        return Err(Error::new(ErrorKind::NotFound, "folder not found"));
    }

    println!("cargo:rerun-if-changed={}", input_dir.display());
    println!("cargo:info=generating broto-buff bindings for files in {input_dir:?}");

    let mut versions: Vec<Version> = vec![];

    for entry in WalkDir::new(input_dir)
        .min_depth(1)
        .max_depth(1)
        .sort_by_file_name()
    {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                println!("cargo:warning=failed to handle entry due to {err}");
                continue;
            }
        };

        let path = entry.path();
        if path.is_file() {
            match read_spec(&parse, path, ext_filter)? {
                Some((name, spec)) => versions.push(Version {
                    name,
                    specs: vec![],
                    single: Some(spec),
                    folder: None,
                }),
                None => println!("cargo:warning=path {path:?} is not valid"),
            }
        } else if path.is_dir() {
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let mut specs = vec![];
            let mut folder = None;
            for inner in WalkDir::new(path)
                .min_depth(1)
                .max_depth(1)
                .sort_by_file_name()
                .into_iter()
                .filter_map(std::result::Result::ok)
                .filter(|e| e.path().is_file())
            {
                match read_spec(&parse, inner.path(), ext_filter)? {
                    Some((module, spec)) if module == FOLDER_SPEC => {
                        spec.validate_folder_spec().map_err(|e| {
                            Error::new(
                                ErrorKind::InvalidData,
                                format!("{}: {e}", inner.path().display()),
                            )
                        })?;
                        folder = Some(spec);
                    }
                    Some(spec) => specs.push(spec),
                    None => println!("cargo:warning=path {:?} is not valid", inner.path()),
                }
            }
            if specs.is_empty() {
                println!("cargo:warning=folder {path:?} has no specification files");
            } else {
                versions.push(Version {
                    name: name.to_string(),
                    specs,
                    single: None,
                    folder,
                });
            }
        }
    }

    let names: Vec<String> = versions.iter().map(|v| v.name.clone()).collect();

    // Render everything before touching the output, so that a bad specification
    // fails the build without changing the previous output.
    let mut files: Vec<(PathBuf, String)> = vec![(
        PathBuf::from("mod.rs"),
        make_mod_rs(&names, options.version),
    )];
    if options.version {
        files.push((PathBuf::from("version.rs"), make_version_rs(&names, &options.version_derive)));
    }
    for version in &versions {
        let invalid = |file: &str, err: SpecError| {
            Error::new(
                ErrorKind::InvalidData,
                format!("{}/{file}: {err}", version.name),
            )
        };

        if let Some(spec) = &version.single {
            let content = spec.render().map_err(|e| invalid(&version.name, e))?;
            files.push((PathBuf::from(format!("{}.rs", version.name)), content));
            continue;
        }

        let dir = PathBuf::from(&version.name);
        let mut groups: Vec<protocol::GroupRef> = version
            .specs
            .iter()
            .filter(|(_, spec)| spec.group.is_some() && spec.parent.is_none())
            .map(|(module, spec)| protocol::GroupRef { module, spec })
            .collect();
        protocol::sort_groups(&mut groups);

        for (name, spec) in &version.specs {
            let content = spec
                .render_in(spec.group.is_some())
                .map_err(|e| invalid(name, e))?;
            files.push((dir.join(format!("{name}.rs")), content));
        }

        let members: Vec<String> = version.specs.iter().map(|(n, _)| n.clone()).collect();
        let mut module = make_submod_rs(&members);
        if !groups.is_empty() {
            let protocol = version
                .folder
                .as_ref()
                .and_then(|spec| spec.protocol.clone())
                .unwrap_or_default();
            module.push('\n');
            module.push_str(
                &protocol::render_protocol(&groups, &protocol).map_err(|e| invalid("mod", e))?,
            );
        }
        files.push((dir.join("mod.rs"), module));
    }

    let staging = staging_dir(output_dir);
    let result = write_changes(&files, &staging, output_dir, options);
    _ = remove_dir_all(&staging);
    result
}

/// Formats `files` in `staging`, and brings `output_dir` (and the inline file) up to date.
fn write_changes(
    files: &[(PathBuf, String)],
    staging: &Path,
    output_dir: &Path,
    options: &Options,
) -> Result<()> {
    _ = remove_dir_all(staging);
    for (path, content) in files {
        let path = staging.join(path);
        if let Some(dir) = path.parent() {
            create_dir_all(dir)?;
        }
        write(&path, content)?;
    }
    // rustfmt follows `mod` declarations, so it runs once every file exists.
    for (path, _) in files {
        rustfmt(&staging.join(path))?;
    }

    let mut keep = HashSet::new();
    for (path, _) in files {
        keep.insert(output_dir.join(path));
        update(&output_dir.join(path), &read_to_string(staging.join(path))?)?;
    }
    remove_stale(output_dir, &keep)?;

    if let Some(inline) = &options.inline {
        let content = inline_module(&staging.join("mod.rs"), true)?;
        let path = staging.join("inline.rs");
        write(&path, content)?;
        rustfmt(&path)?;
        update(inline, &read_to_string(&path)?)?;
    }
    Ok(())
}

/// Writes `content` to `path` unless it is already there.
fn update(path: &Path, content: &str) -> Result<()> {
    if read_to_string(path).is_ok_and(|current| current == content) {
        return Ok(());
    }
    if let Some(dir) = path.parent() {
        create_dir_all(dir)
            .inspect_err(|e| println!("cargo:warning=failed to create dir {dir:?}: {e}"))?;
    }
    write(path, content).inspect_err(|e| println!("cargo:warning=failed to write {path:?}: {e}"))
}

/// Removes the Rust files of `dir` that are not in `keep`, and the folders that are left empty.
fn remove_stale(dir: &Path, keep: &HashSet<PathBuf>) -> Result<()> {
    let Ok(entries) = read_dir(dir) else {
        return Ok(());
    };
    for entry in entries {
        let path = entry?.path();
        if path.is_dir() {
            remove_stale(&path, keep)?;
            _ = remove_dir(&path);
        } else if path.extension().is_some_and(|e| e == "rs") && !keep.contains(&path) {
            remove_file(&path)?;
        }
    }
    Ok(())
}

/// Where the output is formatted before it is compared with the existing one: next to the
/// output directory, so that rustfmt finds the same configuration.
fn staging_dir(output_dir: &Path) -> PathBuf {
    let name = output_dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    output_dir.with_file_name(format!(".{name}.broto-buff"))
}

/// The source of the module file `path` with its `mod x;` declarations replaced by the content
/// of the modules, for a folder tree generated by [`generate_with`].
fn inline_module(path: &Path, top: bool) -> Result<String> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut out = String::new();
    for line in read_to_string(path)?.lines() {
        // Only the top of the file keeps the header, an inlined module would repeat it.
        if line == HEADER && !top {
            continue;
        }
        let trimmed = line.trim();
        let declaration = trimmed
            .strip_prefix("pub mod ")
            .map(|name| ("pub ", name))
            .or_else(|| trimmed.strip_prefix("mod ").map(|name| ("", name)))
            .and_then(|(vis, name)| Some((vis, name.strip_suffix(';')?)));
        match declaration {
            Some((vis, name)) if is_module_name(name) => {
                let file = dir.join(format!("{name}.rs"));
                let file = if file.is_file() {
                    file
                } else {
                    dir.join(name).join("mod.rs")
                };
                out.push_str(&format!(
                    "{vis}mod {name} {{\n{}\n}}\n",
                    inline_module(&file, false)?
                ));
            }
            _ => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    Ok(out)
}

fn is_module_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A generated protocol version: either a single specification file (`v1.yaml`)
/// or a folder of specification files (`v1/foo.yaml`, `v1/bar.yaml`).
struct Version {
    name: String,
    /// The files of a folder version, as `(module name, specification)`.
    specs: Vec<(String, Specification)>,
    /// The specification of a single-file version.
    single: Option<Specification>,
    /// The `mod` file of a folder version, which configures its top-level protocol.
    folder: Option<Specification>,
}

/// Reads and parses `path` if its name matches `ext_filter`, returning the module name
/// (the file name up to the first `.`) and the specification.
/// A file that cannot be read or parsed is an error that names the file.
fn read_spec<P>(parse: &P, path: &Path, ext_filter: &str) -> Result<Option<(String, Specification)>>
where
    P: Parse,
    P::Error: std::error::Error,
{
    let Some(filename) = path.file_name().and_then(|n| n.to_str()) else {
        return Ok(None);
    };
    if !filename.contains(ext_filter) {
        return Ok(None);
    }
    println!("cargo:info=found file {filename}");

    let content = read_to_string(path)
        .map_err(|e| Error::new(e.kind(), format!("{}: {e}", path.display())))?;
    let spec = parse
        .parse(&content)
        .map_err(|e| Error::new(ErrorKind::InvalidData, format!("{}: {e}", path.display())))?;
    Ok(filename
        .split('.')
        .next()
        .map(|module| (module.to_string(), spec)))
}

fn make_submod_rs(members: &[String]) -> String {
    let mut content = String::from(HEADER);
    content.push('\n');
    for member in members {
        content.push_str(&format!("pub mod {member};\n"));
    }
    content
}

fn make_mod_rs(versions: &[String], version: bool) -> String {
    let mut content = String::default();

    content.push_str(HEADER);
    content.push('\n');
    if version {
        content.push_str("mod version;\n");
        content.push_str("pub use version::*;\n");
    }

    for variant in versions.iter().map(|s| s.split('.').next().unwrap_or(s)) {
        content.push_str(&format!("pub mod {variant};\n"));
    }

    content
}

fn make_version_rs(versions: &[String], derive: &[String]) -> String {
    let mut content = String::default();

    content.push_str(HEADER);
    content.push('\n');
    let mut header = String::new();
    write_type_header(&mut header, &None, derive, &[]).expect("writing to a String cannot fail");
    content.push_str(&header);
    content.push_str("pub enum Version {\n");
    for variant in versions.iter().map(|s| s.split('.').next().unwrap_or(s)) {
        content.push('\t');
        content.push_str(&variant[0..1].to_uppercase());
        content.push_str(&variant[1..]);
        content.push_str(",\n");
    }
    content.push_str("}\n");
    content
}

fn rustfmt(path: &Path) -> Result<()> {
    let status = Command::new("rustfmt")
        .arg("--edition")
        .arg("2024")
        .arg(path)
        .status()?;

    if !status.success() {
        return Err(Error::other(format!(
            "rustfmt failed for {}",
            path.display()
        )));
    }

    Ok(())
}
