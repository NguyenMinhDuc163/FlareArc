//! Translation catalogues. To add a language: copy `en/` to a new folder, translate the values,
//! add the folder as a module here and add an arm to `entries`.

use super::Lang;

/// Pairs of (key, text). Text may hold {name} variables; every language uses the same ones.
pub type Entries = &'static [(&'static str, &'static str)];

pub mod en;
pub mod vi;

pub fn entries(lang: Lang) -> &'static [Entries] {
    match lang {
        Lang::En => en::ALL,
        Lang::Vi => vi::ALL,
    }
}
