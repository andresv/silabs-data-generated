use std::env;
use std::path::{Path, PathBuf};

enum GetOneError {
    None,
    Multiple,
}

trait IteratorExt: Iterator {
    fn get_one(self) -> Result<Self::Item, GetOneError>;
}

impl<T: Iterator> IteratorExt for T {
    fn get_one(mut self) -> Result<Self::Item, GetOneError> {
        match self.next() {
            None => Err(GetOneError::None),
            Some(res) => match self.next() {
                Some(_) => Err(GetOneError::Multiple),
                None => Ok(res),
            },
        }
    }
}

/// Read a generated one-item-per-line list and join it with spaces.
fn read_list(path: &Path) -> String {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()));
    text.lines().filter(|l| !l.is_empty()).collect::<Vec<_>>().join(" ")
}

fn main() {
    let crate_dir = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());

    let chip_name = match env::vars()
        .map(|(a, _)| a)
        .filter(|x| x.starts_with("CARGO_FEATURE_EFR32") || x.starts_with("CARGO_FEATURE_EFM32"))
        .get_one()
    {
        Ok(x) => x,
        Err(GetOneError::None) => panic!("No silabs-metapac chip feature enabled (e.g. --features efr32mg26b211f2048im68)"),
        Err(GetOneError::Multiple) => panic!("Multiple silabs-metapac chip features enabled — pick one"),
    }
    .strip_prefix("CARGO_FEATURE_")
    .unwrap()
    .to_ascii_lowercase();

    let chip_dir = crate_dir.join("src/chips").join(&chip_name);
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for (enabled, file) in [(cfg!(feature = "rt"), "device.x"), (cfg!(feature = "memory-x"), "memory.x")] {
        if enabled {
            let from = chip_dir.join(file);
            println!("cargo:rerun-if-changed={}", from.display());
            std::fs::copy(&from, out_dir.join(file)).unwrap_or_else(|e| panic!("copy {}: {e}", from.display()));
        }
    }
    println!("cargo:rustc-link-search={}", out_dir.display());

    // Give `lib.rs` the chip's pac.rs and metadata.rs paths, so it needs one
    // `include!(env!(...))` and not one cfg-gated `include!` per chip.
    println!("cargo:rustc-env=SILABS_METAPAC_PAC_PATH=chips/{}/pac.rs", chip_name);
    println!(
        "cargo:rustc-env=SILABS_METAPAC_METADATA_PATH=chips/{}/metadata.rs",
        chip_name
    );

    // `links = "silabs-metapac"` metadata. Cargo passes each key to the
    // build script of every direct dependent as `DEP_SILABS_METAPAC_<KEY>`.
    // A dependent re-emits `cfgs` as `cargo:rustc-cfg` and `check_cfgs` as
    // `cargo:rustc-check-cfg`. Then it can use `#[cfg(letimer_s0v1)]` without
    // its own chip features. Both lists are space-separated.
    println!("cargo::metadata=chip={chip_name}");
    println!(
        "cargo::metadata=cfgs={}",
        read_list(&crate_dir.join("src/chips").join(&chip_name).join("cfgs.txt"))
    );
    println!("cargo::metadata=check_cfgs={}", read_list(&crate_dir.join("src/check_cfgs.txt")));

    println!("cargo:rerun-if-changed=build.rs");
}
