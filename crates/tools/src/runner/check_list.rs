use crate::definition::check::Check;
use crate::gitleaks;

pub fn list_checks() -> Vec<Check> {
    vec![gitleaks::check()]
}
