pub use error::Error;
pub use runner::run_checks::run_checks;

mod definition;
mod error;
mod gitleaks;
mod runner;
