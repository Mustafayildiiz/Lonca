//! Names and ports that keep a development build apart from the installed Lonca.

pub struct Instance {
    /// Tauri identifier; also the data folder name under `%LOCALAPPDATA%` and the pipe name.
    pub identifier: &'static str,
    pub http_port: u16,
    pub otlp_port: u16,
}

const RELEASE: Instance = Instance {
    identifier: "app.lonca.desktop",
    http_port: 47600,
    otlp_port: 47601,
};

const DEVELOPMENT: Instance = Instance {
    identifier: "app.lonca.desktop.dev",
    http_port: 47610,
    otlp_port: 47611,
};

pub const CURRENT: Instance = if cfg!(debug_assertions) {
    DEVELOPMENT
} else {
    RELEASE
};

/// Name of the hook pipe. Tests use `LONCA_DEV_PIPE` to get a pipe of their own; release builds
/// ignore it, otherwise an agent's settings could send the hook to another program.
pub fn pipe_name() -> String {
    #[cfg(debug_assertions)]
    if let Ok(name) = std::env::var("LONCA_DEV_PIPE") {
        return name;
    }
    CURRENT.identifier.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn development_build_shares_nothing_with_the_installed_app() {
        assert_ne!(DEVELOPMENT.identifier, RELEASE.identifier);
        let ports = [
            RELEASE.http_port,
            RELEASE.otlp_port,
            DEVELOPMENT.http_port,
            DEVELOPMENT.otlp_port,
        ];
        for (i, port) in ports.iter().enumerate() {
            assert!(!ports[i + 1..].contains(port), "port {port} is used twice");
        }
    }

    #[test]
    fn test_build_is_a_development_build() {
        assert_eq!(CURRENT.identifier, DEVELOPMENT.identifier);
        assert_eq!(pipe_name(), DEVELOPMENT.identifier);
    }
}
