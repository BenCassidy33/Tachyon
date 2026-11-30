#![allow(warnings)]

pub mod photon;
pub mod utils;

#[global_allocator]
static GLOBAL: jemallocator::Jemalloc = jemallocator::Jemalloc;

use crate::photon::Photon;
use gpui::Entity;

const DEFAULT_HTML: &str = include_str!("../resources/default/default.html");
const DEFAULT_STYLES: &str = include_str!("../resources/default/default.css");

pub struct Tachyon {
    photon: Entity<Photon>,
}

impl Tachyon {
    pub fn start() {
        let photon = Photon::new();
        photon.start();
    }
}
