//! Panel content with regions that highlight under the mouse.

use std::ops::{Deref, DerefMut};

use pumpkin_mod_client::PanelBuilder;
use pumpkin_mod_client::panel::{Content, Region};
use pumpkin_mod_client::types::Rect;

/// Vanilla's slot highlight.
pub const SLOT_HOVER: u32 = 0x80FF_FFFF;
/// Over a page arrow or button.
pub const BUTTON_HOVER: u32 = 0x40FF_FFFF;

/// Ops and keys from the builder; regions kept here, in order (the later one wins).
#[derive(Default)]
pub struct Panel {
    builder: PanelBuilder,
    regions: Vec<Region>,
}

impl Panel {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Clicks (and with `scroll` the wheel) inside `rect` come as `id`; `hover` fills it under the mouse.
    pub fn region(&mut self, id: u32, rect: Rect, scroll: bool, hover: Option<u32>) -> &mut Self {
        self.regions.push(Region {
            id,
            rect,
            scroll,
            hover,
        });
        self
    }

    #[must_use]
    pub fn build(&mut self) -> Content {
        let mut content = self.builder.build();
        content.regions.append(&mut self.regions);
        content
    }
}

impl Deref for Panel {
    type Target = PanelBuilder;

    fn deref(&self) -> &PanelBuilder {
        &self.builder
    }
}

impl DerefMut for Panel {
    fn deref_mut(&mut self) -> &mut PanelBuilder {
        &mut self.builder
    }
}
