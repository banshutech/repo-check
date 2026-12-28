pub use error::Error;
pub use runner::run_checks::run_checks;

mod definition;
mod error;
mod github_actions;
mod gitleaks;
mod runner;
mod rust;
#[cfg(test)]
mod sample_repository;
