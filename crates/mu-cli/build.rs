//! Records the build for `mu version`: the commit, the times, the compiler, the target, the
//! profile, and `ci` or `local`.

use vergen_gitcl::{Build, Cargo, Emitter, Gitcl, Rustc};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-env-changed=CI");
    let by = if std::env::var_os("CI").is_some() {
        "ci"
    } else {
        "local"
    };
    println!("cargo:rustc-env=MU_BUILT_BY={by}");
    println!("cargo:rustc-env=MU_PROFILE={}", std::env::var("PROFILE")?);
    Emitter::default()
        .add_instructions(&Build::builder().build_timestamp(true).build())?
        .add_instructions(&Cargo::builder().target_triple(true).build())?
        .add_instructions(&Rustc::builder().semver(true).build())?
        .add_instructions(
            &Gitcl::builder()
                .sha(true)
                .dirty(false)
                .commit_date(true)
                .build(),
        )?
        .emit()?;
    Ok(())
}
