//! SigmaOS SDL2 windowing/input layer integration — pure runtime model.
#![forbid(unsafe_code)]

/// Detected SDL2 components.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Sdl2Runtime {
    /// `sdl2-config` present.
    pub sdl2_config: bool,
    /// SDL2 shared library present.
    pub lib_present: bool,
    /// `sdl2` auxiliary tools (e.g. `sdl2-image-config`).
    pub tools: Vec<String>,
}

impl Sdl2Runtime {
    /// Whether SDL2 development/runtime support is usable.
    pub fn is_usable(&self) -> bool {
        self.sdl2_config || self.lib_present
    }

    /// SDL hint environment exports for SigmaOS Wayland sessions.
    pub fn env_exports(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        // Prefer the Wayland backend when available; SDL2 falls back to X11.
        out.push(("SDL_VIDEODRIVER".to_string(), "wayland,x11".to_string()));
        out.push(("SDL_AUDIODRIVER".to_string(), "pipewire,pulse".to_string()));
        if self.is_usable() {
            out.push(("SDL_RENDER_DRIVER".to_string(), "opengl".to_string()));
        }
        out
    }

    /// Render environment exports as `KEY=VALUE` lines.
    pub fn render_env(&self) -> String {
        self.env_exports()
            .iter()
            .map(|(k, v)| format!("{k}={v}"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Diagnostics summary line.
    pub fn summary(&self) -> String {
        format!(
            "sdl2-config={} lib={} tools={}",
            self.sdl2_config,
            self.lib_present,
            self.tools.len()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_usable_with_config_aaa() {
        // Arrange
        let rt = Sdl2Runtime {
            sdl2_config: true,
            ..Default::default()
        };
        // Act & Assert
        assert!(rt.is_usable());
    }

    #[test]
    fn test_usable_with_lib_only_aaa() {
        // Arrange
        let rt = Sdl2Runtime {
            lib_present: true,
            ..Default::default()
        };
        // Act & Assert
        assert!(rt.is_usable());
    }

    #[test]
    fn test_empty_not_usable_aaa() {
        // Arrange
        let rt = Sdl2Runtime::default();
        // Act & Assert
        assert!(!rt.is_usable());
    }

    #[test]
    fn test_env_has_videodriver_aaa() {
        // Arrange
        let rt = Sdl2Runtime::default();
        // Act
        let env = rt.env_exports();
        // Assert
        assert!(env
            .iter()
            .any(|(k, v)| k == "SDL_VIDEODRIVER" && v.contains("wayland")));
        assert!(env
            .iter()
            .any(|(k, v)| k == "SDL_AUDIODRIVER" && v.contains("pipewire")));
    }

    #[test]
    fn test_render_driver_only_when_usable_aaa() {
        // Arrange
        let usable = Sdl2Runtime {
            sdl2_config: true,
            ..Default::default()
        };
        let empty = Sdl2Runtime::default();
        // Act & Assert
        assert!(usable
            .env_exports()
            .iter()
            .any(|(k, _)| k == "SDL_RENDER_DRIVER"));
        assert!(!empty
            .env_exports()
            .iter()
            .any(|(k, _)| k == "SDL_RENDER_DRIVER"));
    }

    #[test]
    fn test_summary_format_aaa() {
        // Arrange
        let rt = Sdl2Runtime {
            sdl2_config: true,
            lib_present: false,
            tools: vec!["sdl2-image-config".into()],
        };
        // Act
        let s = rt.summary();
        // Assert
        assert_eq!(s, "sdl2-config=true lib=false tools=1");
    }
}
