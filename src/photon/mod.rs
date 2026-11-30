mod colors;
mod dom_manager;
mod element;
mod style_manager;

use gpui::{
    AnyElement, App, AppContext, Application, Bounds, IntoElement, ParentElement, Render, Styled,
    WindowOptions, div, px, size,
};
use scraper::Html;

use crate::photon::{dom_manager::DomManager, style_manager::StyleManager};

pub struct Photon {
    dom_manager: DomManager,
    error: Option<anyhow::Error>,
}

impl Photon {
    pub fn new() -> Self {
        Self {
            // dom_manager: DomManager::new(DomManager::parse(crate::DEFAULT_HTML)),
            dom_manager: DomManager::new(DomManager::parse(
                "<div style='color: black;'>Hello World!</div>",
            )),

            error: None,
        }
    }

    pub fn start(self) {
        Application::new().run(|cx: &mut App| {
            let bounds = Bounds::centered(None, size(px(500.), px(500.)), cx);
            let opts = WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(bounds)),
                ..Default::default()
            };

            cx.open_window(opts, |_, cx| cx.new(|_| self)).unwrap();
        });
    }
}

impl Render for Photon {
    fn render(
        &mut self,
        window: &mut gpui::Window,
        cx: &mut gpui::prelude::Context<Self>,
    ) -> impl gpui::prelude::IntoElement {
        let el = match self.dom_manager.into_gpui(window) {
            Ok(el) => el.into_any_element(),
            Err(err) => {
                self.error = Some(err);
                div().into_any_element()
            }
        };

        if let Some(err) = &self.error {
            dbg!(err);
            todo!()
        }

        el
    }
}
