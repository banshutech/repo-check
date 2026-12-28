use conventions::Report;
use repository::Repository;
use std::path::Path;

#[test]
fn this_repository_follows_its_own_conventions() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let repository = Repository::read(&root).expect("the source is in a repository");
    assert_eq!(Report::new(&repository).entries, []);
}
