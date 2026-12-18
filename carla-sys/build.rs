use anyhow::{Context, Result, bail};
use std::{env, str::FromStr};

#[cfg(not(feature = "docs-only"))]
use std::path::{Path, PathBuf};

#[cfg(not(feature = "docs-only"))]
use std::fs::File;

#[cfg(not(feature = "docs-only"))]
use std::fs;

#[cfg(not(feature = "docs-only"))]
use once_cell::sync::Lazy;

#[cfg(not(feature = "docs-only"))]
use anyhow::anyhow;

#[cfg(not(feature = "docs-only"))]
use carla_src::libcarla_client;

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
use std::{collections::HashMap, io};

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
use tar::Archive;

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
use std::io::BufReader;

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
use sha2::{Digest, Sha256};

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
#[derive(Debug, serde::Deserialize)]
struct PrebuiltEntry {
    url: String,
    sha256: String,
}

#[cfg(not(feature = "docs-only"))]
static TAG: Lazy<String> = Lazy::new(|| {
    format!(
        "{}-{}",
        carla_version().as_str(),
        env::var("TARGET").expect("TARGET environment variable not set"),
    )
});

#[cfg(not(feature = "docs-only"))]
static OUT_DIR: Lazy<PathBuf> = Lazy::new(|| {
    PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR environment variable not set"))
});

#[cfg(not(feature = "docs-only"))]
static PREBUILD_NAME: Lazy<String> = Lazy::new(|| format!("libcarla_client.{}", *TAG));

#[cfg(all(feature = "build-prebuilt", not(feature = "docs-only")))]
static SAVE_PREBUILT_TARBALL: Lazy<PathBuf> = Lazy::new(|| {
    let file_name = format!("{}.tar.zstd", *PREBUILD_NAME);
    GENERATED_DIR.join(file_name)
});

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
static DOWNLOAD_PREBUILT_TARBALL: Lazy<PathBuf> = Lazy::new(|| {
    let file_name = format!("{}.tar.zstd", *PREBUILD_NAME);
    OUT_DIR.join(file_name)
});

#[cfg(not(feature = "docs-only"))]
static CARGO_MANIFEST_DIR: Lazy<&Path> = Lazy::new(|| Path::new(env!("CARGO_MANIFEST_DIR")));

#[cfg(all(feature = "build-prebuilt", not(feature = "docs-only")))]
static GENERATED_DIR: Lazy<PathBuf> = Lazy::new(|| CARGO_MANIFEST_DIR.join("generated"));

#[cfg(not(feature = "docs-only"))]
// main() resolves (and reports errors for) the version before anything reads
// this, and pins CARLA_VERSION in the environment, so this cannot fail there.
static CARLA_VERSION: Lazy<CarlaVersion> =
    Lazy::new(|| parse_carla_version().expect("CARLA version resolved in main()"));

/// Returns the cached CARLA version
#[cfg(not(feature = "docs-only"))]
fn carla_version() -> CarlaVersion {
    *CARLA_VERSION
}

fn main() -> Result<()> {
    // Set rerun triggers
    println!("cargo:rerun-if-env-changed=CARLA_DIR");
    println!("cargo:rerun-if-env-changed=CARLA_VERSION");

    // Resolve the CARLA version (CARLA_VERSION env > `carla-XXXX` feature).
    // Fail with the resolver's message rather than a panic backtrace.
    let version = parse_carla_version()?;

    // carla-src's helpers (libs(), build(), install()) read CARLA_VERSION from
    // the environment; make it agree with the resolved version even when the
    // version came from a feature.
    // SAFETY: the build script is single-threaded at this point.
    unsafe { env::set_var("CARLA_VERSION", version.as_str()) };

    // Pass CARLA_VERSION to compiler
    println!("cargo:rustc-env=CARLA_VERSION={}", version.as_str());

    // Export version for dependent crates (available as DEP_CARLA_CARLA_VERSION
    // through `links = "carla"`), in every build mode including docs-only.
    println!("cargo:carla_version={}", version.as_str());

    #[cfg_attr(feature = "docs-only", allow(unused_variables))]
    let cfgs = emit_version_cfgs(version);

    // Skip build if docs-only feature presents.
    #[cfg(feature = "docs-only")]
    {
        Ok(())
    }

    #[cfg(not(feature = "docs-only"))]
    {
        // Prepare CARLA installation
        let install_dir = load_carla_install_dir()?;
        let carla_lib_dir = install_dir.join("lib");
        let carla_include_dir = install_dir.join("include");

        #[cfg(feature = "build-prebuilt")]
        create_tarball(&install_dir, &*SAVE_PREBUILT_TARBALL)?;

        // Add library search paths
        println!("cargo:rustc-link-search=native={}", carla_lib_dir.display());

        // Link libraries
        for lib in libcarla_client::libs() {
            println!("cargo:rustc-link-lib={lib}");
        }

        // Compile the cxx bridges (src/ffi/*.rs) and the C++ wrappers they bind.
        let csrc_dir = CARGO_MANIFEST_DIR.join("csrc");

        let bridges = bridge_files()?;
        let mut builder = cxx_build::bridges(&bridges);
        builder.include(&csrc_dir);
        // CARLA's headers (and the boost, rpclib and recast ones installed beside them)
        // are system headers to us: no warnings from code we don't own.
        builder.flag(format!("-isystem{}", carla_include_dir.display()));
        builder.std(match version {
            CarlaVersion::V0_10_0 | CarlaVersion::V1_0 => "c++20",
            _ => "c++17",
        });

        // Suppress warnings from external libraries (msgpack, boost)
        builder.flag_if_supported("-Wno-class-memaccess");
        builder.flag_if_supported("-Wno-unused-parameter");

        // The C++ defines, the same set as the version cfgs.
        for define in cfgs {
            builder.define(&define.to_uppercase(), None);
        }

        builder.compile("carla_rust");

        for bridge in &bridges {
            println!("cargo:rerun-if-changed={}", bridge.display());
        }
        println!("cargo:rerun-if-changed={}", csrc_dir.display());
        // The directory itself, so adding a bridge file reruns this script.
        println!(
            "cargo:rerun-if-changed={}",
            CARGO_MANIFEST_DIR.join("src/ffi").display()
        );

        Ok(())
    }
}

/// Every Rust file under src/ffi is a cxx bridge.
#[cfg(not(feature = "docs-only"))]
fn bridge_files() -> Result<Vec<PathBuf>> {
    let dir = CARGO_MANIFEST_DIR.join("src/ffi");
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    files.retain(|p| p.extension().is_some_and(|e| e == "rs") && !p.ends_with("mod.rs"));
    files.sort();
    Ok(files)
}

#[cfg(not(feature = "docs-only"))]
fn load_carla_install_dir() -> Result<PathBuf> {
    #[cfg(feature = "build-prebuilt")]
    let install_dir = {
        let src_dir = env::var_os("CARLA_DIR").map(PathBuf::from).ok_or_else(|| {
            anyhow!(
                "CARLA_DIR environment variable is required when using 'build-prebuilt' feature"
            )
        })?;
        let src_dir = resolve_carla_dir(&src_dir)?;
        build_libcarla_client(&src_dir)?;
        install_libcarla_client(&src_dir)?
    };

    #[cfg(not(feature = "build-prebuilt"))]
    let install_dir = {
        match env::var_os("CARLA_DIR") {
            Some(src_dir) => {
                let src_dir = resolve_carla_dir(&PathBuf::from(src_dir))?;
                install_libcarla_client(src_dir)?
            }
            None => {
                extract_prebuilt_libcarla_client()?
                    .ok_or_else(|| anyhow!("No prebuild binaries for profile {}. \
                                            Please use 'build-prebuilt' feature to compile from source code", *TAG))?
            }
        }
    };

    Ok(install_dir)
}

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
fn extract_prebuilt_libcarla_client() -> Result<Option<PathBuf>> {
    let Some(tarball) = download_tarball()? else {
        return Ok(None);
    };
    let tgt_dir = OUT_DIR.join("libcarla_client");
    extract_tarball(&tarball, &tgt_dir)?;

    let install_dir = tgt_dir.join(&*PREBUILD_NAME);
    Ok(Some(install_dir))
}

#[cfg(all(feature = "build-prebuilt", not(feature = "docs-only")))]
fn build_libcarla_client(src_dir: impl AsRef<Path>) -> Result<()> {
    libcarla_client::clean(&src_dir)?;
    libcarla_client::build(&src_dir)?;
    Ok(())
}

#[cfg(not(feature = "docs-only"))]
fn install_libcarla_client(src_dir: impl AsRef<Path>) -> Result<PathBuf> {
    let install_dir = CARGO_MANIFEST_DIR.join("generated").join(&*PREBUILD_NAME);
    fs::create_dir_all(&install_dir)?;
    libcarla_client::install(&src_dir, &install_dir)?;
    Ok(install_dir)
}

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
fn extract_tarball(tarball: &Path, tgt_dir: &Path) -> io::Result<()> {
    let reader = BufReader::new(File::open(tarball)?);
    let dec = zstd::Decoder::new(reader)?;
    let mut archive = Archive::new(dec);
    archive.unpack(tgt_dir)?;
    Ok(())
}

#[cfg(all(feature = "build-prebuilt", not(feature = "docs-only")))]
fn create_tarball(src_dir: &Path, tarball: &Path) -> Result<()> {
    use std::io::BufWriter;

    let prefix = {
        macro_rules! invalid_file_name {
            ($reason:expr) => {
                anyhow!("Invalid tarlball path '{}'. {}", tarball.display(), $reason)
            };
        }

        let file_name = tarball
            .file_name()
            .ok_or_else(|| invalid_file_name!("It does not have a file name."))?;
        let file_name = file_name.to_str().ok_or_else(|| {
            invalid_file_name!("The file name should only contains ASCII characters.")
        })?;
        file_name
            .strip_suffix(".tar.zstd")
            .ok_or_else(|| anyhow!("The path does not ends in .tar.zstd"))?
    };

    let file_writer = BufWriter::new(File::create(tarball)?);

    let n_threads = std::thread::available_parallelism()?.get();

    let enc = {
        let mut enc = zstd::Encoder::new(file_writer, 3)?;
        enc.include_checksum(true)?;
        enc.multithread(n_threads as u32)?;
        enc.auto_finish()
    };
    let mut tar = tar::Builder::new(enc);
    tar.append_dir_all(format!("{prefix}/"), src_dir)?;
    tar.finish()?;

    Ok(())
}

#[cfg(all(not(feature = "build-prebuilt"), not(feature = "docs-only")))]
fn download_tarball() -> Result<Option<PathBuf>> {
    use std::io::{BufWriter, prelude::*};

    let index_file = CARGO_MANIFEST_DIR.join("index.json5");

    let text = fs::read_to_string(index_file)?;
    let index: HashMap<String, Option<PrebuiltEntry>> = json5::from_str(&text)?;

    // Check if entry exists in index
    let entry = match index.get(&*TAG) {
        Some(Some(entry)) => entry,
        Some(None) => {
            // Entry exists but is null (prebuilt not available yet)
            return Ok(None);
        }
        None => {
            // Entry doesn't exist in index
            return Ok(None);
        }
    };

    // Download the tarball
    let mut reader = ureq::get(&entry.url).call()?.into_body().into_reader();
    let mut writer = BufWriter::new(File::create(&*DOWNLOAD_PREBUILT_TARBALL)?);
    io::copy(&mut reader, &mut writer)?;
    writer.flush()?;
    drop(writer);

    // Verify SHA256 checksum
    let mut file = File::open(&*DOWNLOAD_PREBUILT_TARBALL)?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut hasher)?;
    let hash = format!("{:x}", hasher.finalize());

    if hash != entry.sha256 {
        bail!(
            "SHA256 verification failed for downloaded tarball.\nExpected: {}\nGot:      {}",
            entry.sha256,
            hash
        );
    }

    println!(
        "cargo:warning=SHA256 verification passed for {}",
        TAG.as_str()
    );

    Ok(Some(DOWNLOAD_PREBUILT_TARBALL.to_path_buf()))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum CarlaVersion {
    V0_9_16,
    V0_9_15,
    V0_9_14,
    V0_10_0,
    V1_0,
}

impl FromStr for CarlaVersion {
    type Err = anyhow::Error;

    fn from_str(ver_text: &str) -> Result<Self, Self::Err> {
        let ver = match ver_text {
            "1.0" => Self::V1_0,
            "0.10.0" => Self::V0_10_0,
            "0.9.16" => Self::V0_9_16,
            "0.9.15" => Self::V0_9_15,
            "0.9.14" => Self::V0_9_14,
            _ => bail!(
                "unsupported CARLA version: '{}'. Supported versions: 0.9.14, 0.9.15, 0.9.16, 0.10.0, 1.0",
                ver_text
            ),
        };
        Ok(ver)
    }
}

impl CarlaVersion {
    fn as_str(&self) -> &str {
        match self {
            CarlaVersion::V1_0 => "1.0",
            CarlaVersion::V0_10_0 => "0.10.0",
            CarlaVersion::V0_9_16 => "0.9.16",
            CarlaVersion::V0_9_15 => "0.9.15",
            CarlaVersion::V0_9_14 => "0.9.14",
        }
    }
}

/// Resolve CARLA_DIR to an absolute path.
///
/// If the path is relative, it is resolved against the workspace root
/// (parent of CARGO_MANIFEST_DIR) since build scripts run from the
/// package directory, not the directory where `cargo` was invoked.
#[cfg(not(feature = "docs-only"))]
fn resolve_carla_dir(path: &Path) -> Result<PathBuf> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }

    // Try the path as-is first (works if cargo was invoked from the package dir)
    if path.exists() {
        return fs::canonicalize(path)
            .with_context(|| format!("Failed to resolve CARLA_DIR path: {}", path.display()));
    }

    // Try relative to workspace root (parent of CARGO_MANIFEST_DIR)
    let workspace_root = CARGO_MANIFEST_DIR
        .parent()
        .ok_or_else(|| anyhow!("Cannot determine workspace root"))?;
    let resolved = workspace_root.join(path);
    if resolved.exists() {
        return fs::canonicalize(&resolved)
            .with_context(|| format!("Failed to resolve CARLA_DIR path: {}", resolved.display()));
    }

    bail!(
        "CARLA_DIR '{}' not found (tried relative to CWD and workspace root '{}')",
        path.display(),
        workspace_root.display()
    )
}

/// Cargo features that select a CARLA version, as `(feature, version)`.
const VERSION_FEATURES: &[(&str, CarlaVersion)] = &[
    ("carla-0914", CarlaVersion::V0_9_14),
    ("carla-0915", CarlaVersion::V0_9_15),
    ("carla-0916", CarlaVersion::V0_9_16),
    ("carla-0100", CarlaVersion::V0_10_0),
    ("carla-10", CarlaVersion::V1_0),
];

/// Version used when nothing selects one and only docs are built (docs.rs).
const DOCS_ONLY_VERSION: CarlaVersion = CarlaVersion::V0_10_0;

/// Resolve the CARLA version this build targets.
///
/// Precedence: the `CARLA_VERSION` environment variable, then exactly one
/// `carla-XXXX` Cargo feature. Two features, or neither (outside docs-only),
/// is an error: the CARLA APIs differ per version, so guessing would compile
/// against the wrong one.
fn parse_carla_version() -> Result<CarlaVersion> {
    if let Some(ver) = env::var_os("CARLA_VERSION") {
        let Ok(ver) = ver.into_string() else {
            bail!("CARLA_VERSION environment variable contains invalid UTF-8")
        };
        return ver.parse().with_context(|| {
            format!("failed to parse CARLA_VERSION='{ver}' from environment variable")
        });
    }

    let enabled: Vec<(&str, CarlaVersion)> = VERSION_FEATURES
        .iter()
        .copied()
        .filter(|(name, _)| {
            let var = format!("CARGO_FEATURE_{}", name.to_uppercase().replace('-', "_"));
            env::var_os(var).is_some()
        })
        .collect();

    match enabled.as_slice() {
        [(_, version)] => Ok(*version),
        [] if env::var_os("CARGO_FEATURE_DOCS_ONLY").is_some() => Ok(DOCS_ONLY_VERSION),
        [] => bail!(
            "no CARLA version selected. Enable exactly one of the features \
             carla-0914, carla-0915, carla-0916, carla-0100, carla-10 on the `carla` dependency \
             (e.g. `carla = {{ ..., features = [\"carla-0916\"] }}`), \
             or set CARLA_VERSION=<0.9.14|0.9.15|0.9.16|0.10.0|1.0> for this build"
        ),
        many => {
            let names: Vec<&str> = many.iter().map(|(name, _)| *name).collect();
            bail!(
                "conflicting CARLA version features enabled: {}. These features are \
                 mutually exclusive; something in the dependency graph enables more than \
                 one. Enable exactly one, or set CARLA_VERSION to override.",
                names.join(", ")
            )
        }
    }
}

/// Emits the version cfgs: each version's exact cfg plus cumulative "or later" cfgs,
/// the same set as the C++ defines. Runs in every build mode, docs-only included,
/// so documentation shows the items of the selected version.
fn emit_version_cfgs(version: CarlaVersion) -> &'static [&'static str] {
    let cfgs: &'static [&'static str] = match version {
        CarlaVersion::V1_0 => &[
            "carla_version_10",
            "carla_version_0100_plus",
            "carla_version_0916_plus",
            "carla_version_0915_plus",
        ],
        CarlaVersion::V0_10_0 => &[
            "carla_version_0100",
            "carla_version_0100_plus",
            "carla_version_0916_plus",
            "carla_version_0915_plus",
        ],
        CarlaVersion::V0_9_16 => &[
            "carla_version_0916",
            "carla_version_0916_plus",
            "carla_version_0915_plus",
        ],
        CarlaVersion::V0_9_15 => &["carla_version_0915", "carla_version_0915_plus"],
        CarlaVersion::V0_9_14 => &["carla_version_0914"],
    };
    for name in [
        "carla_version_10",
        "carla_version_0100",
        "carla_version_0916",
        "carla_version_0915",
        "carla_version_0914",
        "carla_version_0100_plus",
        "carla_version_0916_plus",
        "carla_version_0915_plus",
    ] {
        println!("cargo:rustc-check-cfg=cfg({name})");
    }
    for name in cfgs {
        println!("cargo:rustc-cfg={name}");
        // cxx-build evaluates `#[cfg]` on bridge items from CARGO_CFG_* variables,
        // which Cargo sets only for its own cfgs; add ours so the C++ side of each
        // bridge sees the same items as the Rust side.
        // SAFETY: the build script is single-threaded.
        unsafe { env::set_var(format!("CARGO_CFG_{}", name.to_uppercase()), "") };
    }

    cfgs
}
