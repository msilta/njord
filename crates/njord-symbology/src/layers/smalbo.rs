//! Geometry Primitives: Point
//!
//! Object: Small Bottom Object (AML)
//!
//! Acronym: smalbo
//!
//! Code: 20718

use crate::layers::prelude::*;

#[derive(Clone, Copy, Debug, Default)]
pub struct Smalbo;

impl Layerable for Smalbo {
    fn pre_tile_encode(&self, feature: &mut ChartFeature, _cx: &Context) {
        feature.point_symbol(match Colour::first(&feature.props) {
            Some(Colour::Red) => Sprite::BOYSAW12,
            _ => Sprite::BOYSPP11,
        });
    }

    fn layers(&self, b: &mut LayerBuilder) -> Vec<Layer> {
        vec![b.point_layer_from_symbol(PointSymbolOpts::default())]
    }
}
