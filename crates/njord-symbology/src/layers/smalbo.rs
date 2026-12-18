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
        let status_values = int_values(&feature.props, "staobj");
        if status_values.contains(&501) {
            // remove logging when done
            tracing::info!("smalbo: Detected (MILEC)");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&502) {
            tracing::info!("smalbo: Classified (MILCO)");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&503) {
            tracing::info!("smalbo: Classified (NON-MILCO)");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&504) {
            tracing::info!("smalbo: Identified (NOMBO)");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&505) {
            tracing::info!("smalbo: Identified (Mine)");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&506) {
            tracing::info!("smalbo: Identified (UXO)");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&507) {
            tracing::info!("smalbo: Countermined");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&508) {
            tracing::info!("smalbo: Neutralised");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&509) {
            tracing::info!("smalbo: Removed");
            feature.point_symbol(Sprite::BOYSPP11);
        } else if status_values.contains(&510) {
            tracing::info!("smalbo: Swept");
            feature.point_symbol(Sprite::BOYSPP11);
        } else {
            tracing::info!("smalbo: Fallback option");
            feature.point_symbol(Sprite::BOYSPP11);
        }
    }

    fn layers(&self, b: &mut LayerBuilder) -> Vec<Layer> {
        vec![b.point_layer_from_symbol(PointSymbolOpts::default())]
    }
}
