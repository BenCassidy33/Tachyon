use gpui::{Div, Hsla, Styled};
use lightningcss::{
    declaration::DeclarationBlock, printer::PrinterOptions, properties::Property,
    values::color::CssColor,
};

use crate::photon::colors::{HSLA, RGBA};

pub struct StyleManager {}

impl StyleManager {
    pub fn new() -> Self {
        Self {}
    }

    pub fn apply_decl_block(mut element: Div, decl_block: &DeclarationBlock) -> Div {
        for (prop, _) in decl_block.iter() {
            element = Self::apply_style(element, prop);
        }

        element
    }

    pub fn apply_style(element: Div, style: &Property<'_>) -> Div {
        match style {
            Property::Color(color) => match color {
                CssColor::RGBA(rgba) => {
                    let color = HSLA::from(RGBA::from(*rgba));
                    element.text_color(color)
                }

                CssColor::LAB(labcolor) => todo!(),
                CssColor::Predefined(predefined_color) => todo!(),
                CssColor::Float(float_color) => todo!(),
                CssColor::LightDark(css_color, css_color1) => todo!(),

                CssColor::System(system_color) => todo!("System Color"),
                CssColor::CurrentColor => element,
            },

            style => todo!(
                "{}",
                style
                    .to_css_string(false, PrinterOptions::default())
                    .unwrap()
            ),
        }
    }
}
