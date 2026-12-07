//! The bundled families the presets name; Exo 2 stands in for the Cyrillic that Chakra Petch lacks.
//! Also loads user `.ttf`/`.otf` fonts from `locales/fonts/` once at startup.

use std::borrow::Cow;

use gpui_kit::App;

macro_rules! font {
    ($file:literal) => {
        Cow::Borrowed(include_bytes!(concat!("../../assets/fonts/", $file, ".ttf")).as_slice())
    };
}

pub fn init(fonts: Vec<(String, Vec<u8>)>, cx: &mut App) {
    cx.text_system()
        .add_fonts(vec![
            font!("ChakraPetch-Regular"),
            font!("ChakraPetch-Medium"),
            font!("ChakraPetch-SemiBold"),
            font!("ChakraPetch-Bold"),
            font!("JetBrainsMono-Regular"),
            font!("JetBrainsMono-Medium"),
            font!("JetBrainsMono-Bold"),
            font!("Exo2-Regular"),
            font!("Exo2-Medium"),
            font!("Exo2-SemiBold"),
            font!("Exo2-Bold"),
        ])
        .expect("bundled fonts load");
    for (name, bytes) in fonts {
        if let Err(error) = cx.text_system().add_fonts(vec![Cow::Owned(bytes)]) {
            log::warn!("font {name} did not load: {error:#}");
        }
    }
}
