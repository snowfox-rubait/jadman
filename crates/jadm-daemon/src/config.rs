use anyhow::Result;
use directories::ProjectDirs;
use serde::Deserialize;
use tokio::fs;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default)]
    pub hooks: HooksConfig,
    #[serde(default = "default_max_concurrent_downloads")]
    pub max_concurrent_downloads: usize,
    #[serde(default = "default_clipboard_enabled")]
    pub clipboard_enabled: bool,
    #[serde(default)]
    pub proxy: ProxyConfig,
}

fn default_max_concurrent_downloads() -> usize {
    5
}

fn default_clipboard_enabled() -> bool {
    true
}

impl Default for Config {
    fn default() -> Self {
        Self {
            hooks: HooksConfig {
                on_float_toggle: default_on_float_toggle(),
            },
            max_concurrent_downloads: default_max_concurrent_downloads(),
            clipboard_enabled: default_clipboard_enabled(),
            proxy: ProxyConfig::default(),
        }
    }
}

#[derive(Debug, Deserialize, Clone, Default)]
pub struct HooksConfig {
    #[serde(default = "default_on_float_toggle")]
    pub on_float_toggle: String,
}

fn default_on_float_toggle() -> String {
    #[cfg(target_os = "linux")]
    {
        "hyprctl dispatch togglespecialworkspace jadm_float".to_string()
    }
    #[cfg(not(target_os = "linux"))]
    {
        "".to_string()
    }
}

#[derive(Debug, Deserialize, Clone)]
pub struct ProxyConfig {
    #[serde(default = "default_proxy_enabled")]
    pub enabled: bool,
    #[serde(default = "default_proxy_port")]
    pub port: u16,
    #[serde(default = "default_proxy_mark")]
    pub mark: u32,
    #[serde(default = "default_proxy_setup_network")]
    pub setup_network: bool,
    #[serde(default = "default_proxy_install_ca")]
    pub install_ca: bool,
}

fn default_proxy_enabled() -> bool {
    false
}
fn default_proxy_port() -> u16 {
    6248
}
fn default_proxy_mark() -> u32 {
    0x6248
}
fn default_proxy_setup_network() -> bool {
    false
}
fn default_proxy_install_ca() -> bool {
    false
}

impl Default for ProxyConfig {
    fn default() -> Self {
        Self {
            enabled: default_proxy_enabled(),
            port: default_proxy_port(),
            mark: default_proxy_mark(),
            setup_network: default_proxy_setup_network(),
            install_ca: default_proxy_install_ca(),
        }
    }
}

impl Config {
    pub async fn load() -> Result<Self> {
        let proj_dirs = ProjectDirs::from("com", "jadm", "jadm")
            .ok_or_else(|| anyhow::anyhow!("Could not determine project directories"))?;

        let config_dir = proj_dirs.config_dir();
        let config_path = config_dir.join("config.toml");

        if config_path.exists() {
            let content = fs::read_to_string(&config_path).await?;
            match toml::from_str(&content) {
                Ok(config) => Ok(config),
                Err(e) => {
                    eprintln!(
                        "Warning: Failed to parse config.toml: {}. Using default config.",
                        e
                    );
                    Ok(Config::default())
                }
            }
        } else {
            Ok(Config::default())
        }
    }
}

pub fn get_socks_token() -> anyhow::Result<String> {
    let proj_dirs = ProjectDirs::from("com", "jadm", "jadm")
        .ok_or_else(|| anyhow::anyhow!("Could not determine project directories"))?;
    let token_path = proj_dirs
        .runtime_dir()
        .map(|d| d.join("jadm_socks_token"))
        .unwrap_or_else(|| std::path::PathBuf::from("/tmp/jadm_socks_token"));

    std::fs::read_to_string(token_path)
        .map_err(|_| anyhow::anyhow!("SOCKS token not found — is jadm-daemon running?"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(toml_text: &str) -> Config {
        toml::from_str(toml_text).expect("valid config")
    }

    /// (max_concurrent_downloads, clipboard_enabled, on_float_toggle,
    ///  proxy enabled, port, mark, setup_network, install_ca)
    type Summary = (usize, bool, String, bool, u16, u32, bool, bool);

    fn summary(c: &Config) -> Summary {
        (
            c.max_concurrent_downloads,
            c.clipboard_enabled,
            c.hooks.on_float_toggle.clone(),
            c.proxy.enabled,
            c.proxy.port,
            c.proxy.mark,
            c.proxy.setup_network,
            c.proxy.install_ca,
        )
    }

    /// The defaults documented in config/default.toml and the README.
    fn documented_defaults() -> Summary {
        (
            5,
            true,
            default_on_float_toggle(),
            false,
            6248,
            0x6248,
            false,
            false,
        )
    }

    #[test]
    fn config_default_matches_the_documented_defaults() {
        assert_eq!(summary(&Config::default()), documented_defaults());
    }

    #[test]
    fn default_toml_template_parses_to_the_documented_defaults() {
        let template = include_str!("../../../config/default.toml");
        // The template spells out the Linux (Hyprland) hook on every OS.
        let mut want = documented_defaults();
        want.2 = "hyprctl dispatch togglespecialworkspace jadm_float".to_string();
        assert_eq!(summary(&parse(template)), want);
    }

    #[test]
    fn empty_tables_keep_every_default() {
        assert_eq!(summary(&parse("[hooks]\n[proxy]\n")), documented_defaults());
    }

    #[test]
    fn top_level_fields_override_independently() {
        let c = parse("max_concurrent_downloads = 2\n[hooks]\n[proxy]\n");
        let mut want = documented_defaults();
        want.0 = 2;
        assert_eq!(summary(&c), want);

        let c = parse("clipboard_enabled = false\n[hooks]\n[proxy]\n");
        let mut want = documented_defaults();
        want.1 = false;
        assert_eq!(summary(&c), want);
    }

    #[test]
    fn partial_hooks_table_overrides_only_its_field() {
        let c = parse("[hooks]\non_float_toggle = \"true\"\n[proxy]\n");
        let mut want = documented_defaults();
        want.2 = "true".to_string();
        assert_eq!(summary(&c), want);
    }

    #[test]
    fn each_proxy_field_overrides_alone_and_keeps_its_siblings() {
        type Case = (&'static str, fn(&mut Summary));
        let cases: [Case; 5] = [
            ("enabled = true", |s| s.3 = true),
            ("port = 7000", |s| s.4 = 7000),
            ("mark = 1", |s| s.5 = 1),
            ("setup_network = true", |s| s.6 = true),
            ("install_ca = true", |s| s.7 = true),
        ];
        for (line, change) in cases {
            let c = parse(&format!("[hooks]\n[proxy]\n{line}\n"));
            let mut want = documented_defaults();
            change(&mut want);
            assert_eq!(summary(&c), want, "[proxy] {line}");
        }
    }

    /// KNOWN BUG, characterized here, not endorsed (#16): with no `[hooks]`
    /// table at all, serde falls back to the derived `HooksConfig::default()`,
    /// so `on_float_toggle` is "" instead of the documented hyprctl command
    /// that `Config::default()` and an empty `[hooks]` table give. A config
    /// that sets only top-level keys silently loses the HUD hook. Fixing the
    /// default is a separate decision; when it is fixed, update this test.
    #[test]
    fn known_bug_missing_hooks_table_leaves_on_float_toggle_empty() {
        let c = parse("max_concurrent_downloads = 3\n");
        assert_eq!(c.hooks.on_float_toggle, "");
        assert_eq!(c.max_concurrent_downloads, 3);
    }

    /// The `[proxy]` table, by contrast, falls back to the hand-written
    /// `ProxyConfig::default()`, so leaving it out keeps the documented values.
    #[test]
    fn missing_proxy_table_keeps_proxy_defaults() {
        let c = parse("[hooks]\n");
        assert_eq!(summary(&c), documented_defaults());
    }
}
