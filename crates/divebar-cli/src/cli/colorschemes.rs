//! List registered colorschemes without reading catalog or inventory files.

use divebar_tui::Colorscheme;

use crate::output::{colorscheme_listing::ColorschemeListing, response::Response};

/// Build an alphabetically ordered listing through the same registry used for loading.
pub(crate) fn run() -> Response<'static> {
    let colorschemes = Colorscheme::builtin_names()
        .iter()
        .map(|&name| {
            let scheme = Colorscheme::load(name).expect("registered built-in colorscheme");
            ColorschemeListing {
                name,
                display_name: scheme.name().to_owned(),
                is_default: name == "tokyonight",
            }
        })
        .collect();
    Response::Colorschemes { colorschemes }
}
