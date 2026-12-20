mod apply;
mod cascade;
mod computed;
mod keywords;
mod property;
mod selector;
mod sheet;
mod value;

pub(crate) use cascade::{pointer_state_reaches_descendants, restyle, sheets_use_pointer_state};
pub(crate) use computed::{ComputedStyle, TextAlign};
pub use sheet::StyleSheet;

pub const CSS_CONTRACT: u32 = 1;
