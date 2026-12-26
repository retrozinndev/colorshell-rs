mod cli;

use libadwaita::Application;
use libadwaita::prelude::*;

fn main() -> glib::ExitCode {
    let app = Application::builder()
        .application_id("dev.retrozinn.Colorshell")
        .build();

    app.connect_activate(|_| init());
    Application::set_default(&app);
    app.run()
}

fn init() {}
