use std::{any, fs::File, io::Read, path::Path};

use anyhow::Context;
use gpui::{Background, Fill, Hsla, ParentElement, Styled, canvas, div, img, px, rgb};
use lightningcss::{
    declaration::DeclarationBlock,
    properties::Property,
    rules::{CssRule, CssRuleList},
    stylesheet::ParserOptions,
};
use scraper::{ElementRef, Html};

use crate::photon::{
    colors::{HSLA, RGBA},
    style_manager::StyleManager,
};

pub struct DomManager {
    pub dom: Html,
    pub style_manager: StyleManager,
}

impl DomManager {
    const DOCUMENT_IDENTIFIER: &str = "<!doctype html>";

    pub fn new(dom: scraper::Html) -> Self {
        Self {
            dom,
            style_manager: StyleManager::new(),
        }
    }

    pub fn with_file(mut file: File) -> anyhow::Result<Self> {
        let mut content = String::new();
        let _ = file.read_to_string(&mut content)?;

        let mut document = Html::parse_document(&content);

        if !document.errors.is_empty() {
            document = Html::parse_fragment(&content);
        }

        Ok(Self {
            dom: document,
            style_manager: StyleManager::new(),
        })
    }

    pub fn from_path<P: AsRef<Path>>(path: P) -> anyhow::Result<Self> {
        Self::with_file(File::open(path)?)
    }

    pub fn parse(html: &str) -> Html {
        if html.len() >= Self::DOCUMENT_IDENTIFIER.len()
            && html[0..Self::DOCUMENT_IDENTIFIER.len()].to_lowercase() == Self::DOCUMENT_IDENTIFIER
        {
            return Html::parse_document(html);
        }

        Html::parse_fragment(html)
    }

    pub fn dom_into_gpui(
        html: &Html,
        window: &mut gpui::Window,
    ) -> anyhow::Result<impl gpui::IntoElement> {
        html.root_element().into_gpui_element(window)
    }

    pub fn into_gpui(&self, window: &mut gpui::Window) -> anyhow::Result<impl gpui::IntoElement> {
        self.dom.root_element().into_gpui_element(window)
    }
}

trait IntoGPUIElement {
    fn into_gpui_element(self, window: &mut gpui::Window)
    -> anyhow::Result<impl gpui::IntoElement>;
}

impl IntoGPUIElement for ElementRef<'_> {
    fn into_gpui_element(
        self,
        window: &mut gpui::Window,
    ) -> anyhow::Result<impl gpui::IntoElement> {
        let mut root = match self.value().name() {
            "html" => div().size_full().bg(rgb(0xFFFFFF)),

            _ => div(),
        };

        if let Some(style_attrs) = self.attr("style") {
            let decl = DeclarationBlock::parse_string(style_attrs, ParserOptions::default())
                .map_err(|e| anyhow::anyhow!("Failed to parse styles: {}", e))?;

            root = StyleManager::apply_decl_block(root, &decl);
        };

        for child in self.children() {
            if let Some(element) = ElementRef::wrap(child) {
                root = root.child(element.into_gpui_element(window)?);
            } else if let Some(text) = child.value().as_text() {
                root = root.child(text.to_string());
            }
        }

        Ok(root)
    }
}
