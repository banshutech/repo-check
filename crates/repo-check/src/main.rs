use std::process::ExitCode;

mod app;
mod summary;

fn main() -> ExitCode {
    app::run()
}
