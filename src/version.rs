pub fn current() -> &'static str {
    option_env!("FLAREARC_VERSION").unwrap_or("dev")
}

pub fn label() -> String {
    match current() {
        "dev" => "dev".into(),
        version => format!("v{version}"),
    }
}
