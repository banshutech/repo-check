use std::path::Path;

pub fn is_python(path: &Path) -> bool {
    let extension = path.extension();
    extension.is_some_and(|extension| {
        ["ipynb", "py", "pyi"]
            .iter()
            .any(|python| extension == *python)
    })
}

pub fn is_notebook(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "ipynb")
}
