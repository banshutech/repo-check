use std::env;
use std::env::VarError;

fn main() -> Result<(), VarError> {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-env=HOST_TARGET={}", env::var("TARGET")?);
    Ok(())
}
