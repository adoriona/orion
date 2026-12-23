pub const USAGE: &str = "usage: orion-host-rust <bundle dir> <host schema> [--out shots dir]";
pub const OUT_FLAG: &str = "--out";
pub const NO_ADAPTER: &str = "no GPU adapter";
pub const NO_DEVICE: &str = "no GPU device";
pub const NO_PNG: &str = "cannot write the PNG";

pub fn unknown_command(name: &str) -> String {
    format!("unknown command {name}")
}

pub fn no_item(args: &serde_json::Value) -> String {
    format!("no item for {args}")
}

pub fn sold_out(name: &str) -> String {
    format!("{name} is sold out")
}

pub fn too_expensive(name: &str, price: i64) -> String {
    format!("{name} costs {price}")
}

pub fn unreadable(path: &str, error: impl std::fmt::Display) -> String {
    format!("cannot read {path}: {error}")
}

pub fn not_over(class: &str) -> String {
    format!("the UI leaves the pointer to the game at .{class}")
}

pub fn missing(class: &str) -> String {
    format!("no element .{class}")
}

pub fn expected(class: &str, want: &str, got: &str) -> String {
    format!(".{class}: expected \"{want}\", got \"{got}\"")
}

pub fn passed(class: &str, text: &str) -> String {
    format!("ok .{class} = {text}")
}

pub fn wrote(path: &str) -> String {
    format!("wrote {path}")
}

pub const PLAYER_ACCEPTS: &str = "player accepts the requested permissions";

pub fn permissions(what: &str, names: &[&str]) -> String {
    match names {
        [] => format!("{what}: none"),
        names => format!("{what}: {}", names.join(" ")),
    }
}
