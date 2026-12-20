use std::time::Duration;

const MIB: usize = 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    pub memory_bytes: usize,
    pub call_time: Duration,
}

impl Limits {
    pub const COMMUNITY: Limits = Limits {
        memory_bytes: 64 * MIB,
        call_time: Duration::from_millis(100),
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    StateRead,
    CommandUi,
    CommandGameplay,
}

const PERMISSION_NAMES: [(Permission, &str); 3] = [
    (Permission::StateRead, "state:read"),
    (Permission::CommandUi, "command:ui"),
    (Permission::CommandGameplay, "command:gameplay"),
];

impl Permission {
    pub const ALL: [Permission; 3] = [
        Permission::StateRead,
        Permission::CommandUi,
        Permission::CommandGameplay,
    ];

    pub fn name(self) -> &'static str {
        PERMISSION_NAMES[self as usize].1
    }

    pub fn parse(name: &str) -> Option<Self> {
        PERMISSION_NAMES
            .iter()
            .find(|(_, n)| *n == name)
            .map(|(p, _)| *p)
    }

    pub fn bit(self) -> u32 {
        1 << self as u32
    }
}

/// A set of permissions; bit `n` is `Permission::ALL[n]`, the same layout as the C API.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Permissions(pub u32);

impl Permissions {
    /// What a community UI gets without asking the player.
    pub const SILENT: Permissions =
        Permissions(1 << Permission::StateRead as u32 | 1 << Permission::CommandUi as u32);

    pub fn contains(self, permission: Permission) -> bool {
        self.0 & permission.bit() != 0
    }

    pub fn with(self, permission: Permission) -> Self {
        Self(self.0 | permission.bit())
    }

    pub fn intersect(self, other: Permissions) -> Self {
        Self(self.0 & other.0)
    }

    pub fn names(self) -> Vec<&'static str> {
        Permission::ALL
            .into_iter()
            .filter(|p| self.contains(*p))
            .map(Permission::name)
            .collect()
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum CommandLevel {
    Ui,
    #[default]
    Gameplay,
}

const LEVEL_NAMES: [(CommandLevel, &str); 2] = [
    (CommandLevel::Ui, "ui"),
    (CommandLevel::Gameplay, "gameplay"),
];

impl CommandLevel {
    pub fn parse(name: &str) -> Option<Self> {
        LEVEL_NAMES
            .iter()
            .find(|(_, n)| *n == name)
            .map(|(l, _)| *l)
    }

    pub fn permission(self) -> Permission {
        match self {
            CommandLevel::Ui => Permission::CommandUi,
            CommandLevel::Gameplay => Permission::CommandGameplay,
        }
    }
}
