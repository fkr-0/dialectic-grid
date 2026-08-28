use crate::world::MaterialId;

/// Semantic terminal roles. Rendering code chooses roles; this module alone owns ANSI escapes.
/// The palette intentionally stays inside the widely supported 16-color SGR set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Frame,
    Title,
    Label,
    Muted,
    Info,
    Good,
    Warning,
    Rare,
    Player,
    Landmark,
    Structure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Theme {
    ansi: bool,
}

impl Theme {
    pub const fn new(ansi: bool) -> Self {
        Self { ansi }
    }

    pub const fn ansi(self) -> bool {
        self.ansi
    }

    pub const fn screen_prelude(self) -> &'static str {
        if self.ansi {
            "\x1b[2J\x1b[H"
        } else {
            ""
        }
    }

    pub fn paint(self, role: Role, text: &str) -> String {
        if !self.ansi || text.is_empty() {
            return text.to_string();
        }
        format!("{}{}{}", Self::prefix(role), text, Self::RESET)
    }

    pub const fn material_role(material: MaterialId) -> Role {
        match material {
            MaterialId::Concrete => Role::Muted,
            MaterialId::Brick | MaterialId::Crate => Role::Structure,
            MaterialId::InkWall | MaterialId::StudyMat => Role::Good,
            MaterialId::NeonGrid => Role::Info,
            MaterialId::ArchiveSteel => Role::Frame,
            MaterialId::CipherGlass => Role::Rare,
        }
    }

    const RESET: &'static str = "\x1b[0m";

    const fn prefix(role: Role) -> &'static str {
        match role {
            // Standard ANSI black keeps the intended dark instrument surface even when a
            // terminal's default theme is light; NO_COLOR still leaves the terminal untouched.
            Role::Frame | Role::Muted => "\x1b[40;90m",
            Role::Title => "\x1b[40;1;96m",
            Role::Label => "\x1b[40;1;97m",
            Role::Info | Role::Landmark => "\x1b[40;96m",
            Role::Good => "\x1b[40;92m",
            Role::Warning | Role::Player => "\x1b[40;93m",
            // Magenta is intentionally reserved for rare unlock/provenance emphasis.
            Role::Rare => "\x1b[40;1;95m",
            Role::Structure => "\x1b[40;37m",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_theme_never_emits_escape_sequences() {
        let theme = Theme::new(false);
        for role in [
            Role::Frame,
            Role::Title,
            Role::Label,
            Role::Muted,
            Role::Info,
            Role::Good,
            Role::Warning,
            Role::Rare,
            Role::Player,
            Role::Landmark,
            Role::Structure,
        ] {
            assert_eq!(theme.paint(role, "signal"), "signal");
        }
    }

    #[test]
    fn material_roles_are_semantic_not_embedded_in_world_data() {
        assert_eq!(Theme::material_role(MaterialId::NeonGrid), Role::Info);
        assert_eq!(Theme::material_role(MaterialId::CipherGlass), Role::Rare);
        assert_eq!(Theme::material_role(MaterialId::ArchiveSteel), Role::Frame);
    }
}
