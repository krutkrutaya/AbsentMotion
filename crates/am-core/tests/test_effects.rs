// Generated comprehensive tests for am-core
#![allow(clippy::too_many_lines)]
#![allow(non_snake_case)]
#![allow(unused_imports)]

use am_core::color::{argb_channels, format_color, lerp_color, parse_color};
use am_core::easing::Easing;
use am_core::effects::EffectCatalog;
use am_core::scene::{blend_values, value_at};
use am_core::{Scene, XmlNode};
use std::path::Path;

fn between(x: u8, y: u8, value: u8) -> bool {
    let lo = x.min(y) as i32 - 1;
    let hi = x.max(y) as i32 + 1;
    let v = value as i32;
    v >= lo && v <= hi
}

#[test]
fn effect_catalog_advancedchromakey() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("advancedchromakey").expect("effect present");
    assert_eq!(eff.id, "advancedchromakey");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ascii() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ascii").expect("effect present");
    assert_eq!(eff.id, "ascii");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_audioreact() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("audioreact").expect("effect present");
    assert_eq!(eff.id, "audioreact");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_audiospectrum() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("audiospectrum").expect("effect present");
    assert_eq!(eff.id, "audiospectrum");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_autoshake() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("autoshake").expect("effect present");
    assert_eq!(eff.id, "autoshake");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_backdrop() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("backdrop").expect("effect present");
    assert_eq!(eff.id, "backdrop");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatblur").expect("effect present");
    assert_eq!(eff.id, "beatblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatflash() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatflash").expect("effect present");
    assert_eq!(eff.id, "beatflash");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatglitch() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatglitch").expect("effect present");
    assert_eq!(eff.id, "beatglitch");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatglow").expect("effect present");
    assert_eq!(eff.id, "beatglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatpulse() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatpulse").expect("effect present");
    assert_eq!(eff.id, "beatpulse");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatrgbsplit() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatrgbsplit").expect("effect present");
    assert_eq!(eff.id, "beatrgbsplit");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatrotate() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatrotate").expect("effect present");
    assert_eq!(eff.id, "beatrotate");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatshake() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatshake").expect("effect present");
    assert_eq!(eff.id, "beatshake");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_beatzoom() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("beatzoom").expect("effect present");
    assert_eq!(eff.id, "beatzoom");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_bend() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("bend").expect("effect present");
    assert_eq!(eff.id, "bend");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_bitwisecorruption() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("bitwisecorruption").expect("effect present");
    assert_eq!(eff.id, "bitwisecorruption");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_blink() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("blink").expect("effect present");
    assert_eq!(eff.id, "blink");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_blockdissolve() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("blockdissolve").expect("effect present");
    assert_eq!(eff.id, "blockdissolve");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_blocknoise() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("blocknoise").expect("effect present");
    assert_eq!(eff.id, "blocknoise");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_blur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("blur").expect("effect present");
    assert_eq!(eff.id, "blur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_bones() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("bones").expect("effect present");
    assert_eq!(eff.id, "bones");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_book3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("book3d").expect("effect present");
    assert_eq!(eff.id, "book3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_box() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("box").expect("effect present");
    assert_eq!(eff.id, "box");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_boxblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("boxblur").expect("effect present");
    assert_eq!(eff.id, "boxblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_brightnesscontrast() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("brightnesscontrast").expect("effect present");
    assert_eq!(eff.id, "brightnesscontrast");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_brokenglass() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("brokenglass").expect("effect present");
    assert_eq!(eff.id, "brokenglass");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_bulge() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("bulge").expect("effect present");
    assert_eq!(eff.id, "bulge");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_bumpmap() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("bumpmap").expect("effect present");
    assert_eq!(eff.id, "bumpmap");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_bumpmap2() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("bumpmap2").expect("effect present");
    assert_eq!(eff.id, "bumpmap2");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_cartoon() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("cartoon").expect("effect present");
    assert_eq!(eff.id, "cartoon");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_channelmixer() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("channelmixer").expect("effect present");
    assert_eq!(eff.id, "channelmixer");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_channelremap() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("channelremap").expect("effect present");
    assert_eq!(eff.id, "channelremap");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_channelremaphsv() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("channelremaphsv").expect("effect present");
    assert_eq!(eff.id, "channelremaphsv");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_checker() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("checker").expect("effect present");
    assert_eq!(eff.id, "checker");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_chromakey() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("chromakey").expect("effect present");
    assert_eq!(eff.id, "chromakey");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_chromaticzoomblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("chromaticzoomblur").expect("effect present");
    assert_eq!(eff.id, "chromaticzoomblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_circularripple() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("circularripple").expect("effect present");
    assert_eq!(eff.id, "circularripple");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_clouds() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("clouds").expect("effect present");
    assert_eq!(eff.id, "clouds");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_cmykhalftone() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("cmykhalftone").expect("effect present");
    assert_eq!(eff.id, "cmykhalftone");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_codedisintegration() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("codedisintegration").expect("effect present");
    assert_eq!(eff.id, "codedisintegration");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_collider2d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("collider2d").expect("effect present");
    assert_eq!(eff.id, "collider2d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_coloradjust() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("coloradjust").expect("effect present");
    assert_eq!(eff.id, "coloradjust");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_colorbalance() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("colorbalance").expect("effect present");
    assert_eq!(eff.id, "colorbalance");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_colorize() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("colorize").expect("effect present");
    assert_eq!(eff.id, "colorize");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_colorwheels() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("colorwheels").expect("effect present");
    assert_eq!(eff.id, "colorwheels");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_contourgradient() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("contourgradient").expect("effect present");
    assert_eq!(eff.id, "contourgradient");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_contourlines() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("contourlines").expect("effect present");
    assert_eq!(eff.id, "contourlines");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_contourstrips() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("contourstrips").expect("effect present");
    assert_eq!(eff.id, "contourstrips");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_copies3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("copies3d").expect("effect present");
    assert_eq!(eff.id, "copies3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_countupdown() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("countupdown").expect("effect present");
    assert_eq!(eff.id, "countupdown");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_crop() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("crop").expect("effect present");
    assert_eq!(eff.id, "crop");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_cross() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("cross").expect("effect present");
    assert_eq!(eff.id, "cross");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_cube() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("cube").expect("effect present");
    assert_eq!(eff.id, "cube");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_curl() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("curl").expect("effect present");
    assert_eq!(eff.id, "curl");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_cylinder() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("cylinder").expect("effect present");
    assert_eq!(eff.id, "cylinder");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_darkglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("darkglow").expect("effect present");
    assert_eq!(eff.id, "darkglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_datamosh() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("datamosh").expect("effect present");
    assert_eq!(eff.id, "datamosh");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_deepglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("deepglow").expect("effect present");
    assert_eq!(eff.id, "deepglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_denoise() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("denoise").expect("effect present");
    assert_eq!(eff.id, "denoise");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_difference() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("difference").expect("effect present");
    assert_eq!(eff.id, "difference");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_differencematte() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("differencematte").expect("effect present");
    assert_eq!(eff.id, "differencematte");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_directionalblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("directionalblur").expect("effect present");
    assert_eq!(eff.id, "directionalblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_directionalecho() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("directionalecho").expect("effect present");
    assert_eq!(eff.id, "directionalecho");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_displacementmap() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("displacementmap").expect("effect present");
    assert_eq!(eff.id, "displacementmap");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_dissolve() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("dissolve").expect("effect present");
    assert_eq!(eff.id, "dissolve");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_dots() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("dots").expect("effect present");
    assert_eq!(eff.id, "dots");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_drawingprogress() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("drawingprogress").expect("effect present");
    assert_eq!(eff.id, "drawingprogress");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_dropshadow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("dropshadow").expect("effect present");
    assert_eq!(eff.id, "dropshadow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_duotone() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("duotone").expect("effect present");
    assert_eq!(eff.id, "duotone");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_echo() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("echo").expect("effect present");
    assert_eq!(eff.id, "echo");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_edgedetect() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("edgedetect").expect("effect present");
    assert_eq!(eff.id, "edgedetect");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_edgeglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("edgeglow").expect("effect present");
    assert_eq!(eff.id, "edgeglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_electricedges() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("electricedges").expect("effect present");
    assert_eq!(eff.id, "electricedges");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ellipsoid() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ellipsoid").expect("effect present");
    assert_eq!(eff.id, "ellipsoid");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_emboss() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("emboss").expect("effect present");
    assert_eq!(eff.id, "emboss");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_energybeam() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("energybeam").expect("effect present");
    assert_eq!(eff.id, "energybeam");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_exposure() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("exposure").expect("effect present");
    assert_eq!(eff.id, "exposure");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_facetrack() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("facetrack").expect("effect present");
    assert_eq!(eff.id, "facetrack");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fade() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fade").expect("effect present");
    assert_eq!(eff.id, "fade");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_feather() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("feather").expect("effect present");
    assert_eq!(eff.id, "feather");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fillbehind() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fillbehind").expect("effect present");
    assert_eq!(eff.id, "fillbehind");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_filmgrain() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("filmgrain").expect("effect present");
    assert_eq!(eff.id, "filmgrain");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fisheye() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fisheye").expect("effect present");
    assert_eq!(eff.id, "fisheye");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_flagwave() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("flagwave").expect("effect present");
    assert_eq!(eff.id, "flagwave");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_flicker() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("flicker").expect("effect present");
    assert_eq!(eff.id, "flicker");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_flip() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("flip").expect("effect present");
    assert_eq!(eff.id, "flip");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fontweight() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fontweight").expect("effect present");
    assert_eq!(eff.id, "fontweight");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fourcolor() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fourcolor").expect("effect present");
    assert_eq!(eff.id, "fourcolor");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fractalridges() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fractalridges").expect("effect present");
    assert_eq!(eff.id, "fractalridges");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fractalwarp() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fractalwarp").expect("effect present");
    assert_eq!(eff.id, "fractalwarp");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fracture3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fracture3d").expect("effect present");
    assert_eq!(eff.id, "fracture3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_fringeclean() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("fringeclean").expect("effect present");
    assert_eq!(eff.id, "fringeclean");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_gaussianblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("gaussianblur").expect("effect present");
    assert_eq!(eff.id, "gaussianblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_glass() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("glass").expect("effect present");
    assert_eq!(eff.id, "glass");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_glitch() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("glitch").expect("effect present");
    assert_eq!(eff.id, "glitch");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_glow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("glow").expect("effect present");
    assert_eq!(eff.id, "glow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_glowscan() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("glowscan").expect("effect present");
    assert_eq!(eff.id, "glowscan");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_gradientmap() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("gradientmap").expect("effect present");
    assert_eq!(eff.id, "gradientmap");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_gradientoverlay() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("gradientoverlay").expect("effect present");
    assert_eq!(eff.id, "gradientoverlay");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_grid() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("grid").expect("effect present");
    assert_eq!(eff.id, "grid");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_gridrepeat() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("gridrepeat").expect("effect present");
    assert_eq!(eff.id, "gridrepeat");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_grunge() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("grunge").expect("effect present");
    assert_eq!(eff.id, "grunge");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_halftone() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("halftone").expect("effect present");
    assert_eq!(eff.id, "halftone");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_halftonelines() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("halftonelines").expect("effect present");
    assert_eq!(eff.id, "halftonelines");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_heart() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("heart").expect("effect present");
    assert_eq!(eff.id, "heart");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hexagontilerotate() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hexagontilerotate").expect("effect present");
    assert_eq!(eff.id, "hexagontilerotate");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hexagontileshift() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hexagontileshift").expect("effect present");
    assert_eq!(eff.id, "hexagontileshift");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hexagontiling() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hexagontiling").expect("effect present");
    assert_eq!(eff.id, "hexagontiling");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hexgrid() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hexgrid").expect("effect present");
    assert_eq!(eff.id, "hexgrid");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hexprism() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hexprism").expect("effect present");
    assert_eq!(eff.id, "hexprism");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_highlightshadow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("highlightshadow").expect("effect present");
    assert_eq!(eff.id, "highlightshadow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hollowbox() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hollowbox").expect("effect present");
    assert_eq!(eff.id, "hollowbox");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hsl() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hsl").expect("effect present");
    assert_eq!(eff.id, "hsl");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_huesaturation() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("huesaturation").expect("effect present");
    assert_eq!(eff.id, "huesaturation");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_hueshift() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("hueshift").expect("effect present");
    assert_eq!(eff.id, "hueshift");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_innerblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("innerblur").expect("effect present");
    assert_eq!(eff.id, "innerblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_innerbulge() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("innerbulge").expect("effect present");
    assert_eq!(eff.id, "innerbulge");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_innerglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("innerglow").expect("effect present");
    assert_eq!(eff.id, "innerglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_invert() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("invert").expect("effect present");
    assert_eq!(eff.id, "invert");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_iridescence() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("iridescence").expect("effect present");
    assert_eq!(eff.id, "iridescence");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_kaleidoscope() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("kaleidoscope").expect("effect present");
    assert_eq!(eff.id, "kaleidoscope");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lensblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lensblur").expect("effect present");
    assert_eq!(eff.id, "lensblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lensflare() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lensflare").expect("effect present");
    assert_eq!(eff.id, "lensflare");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_levels() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("levels").expect("effect present");
    assert_eq!(eff.id, "levels");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lightglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lightglow").expect("effect present");
    assert_eq!(eff.id, "lightglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lightning() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lightning").expect("effect present");
    assert_eq!(eff.id, "lightning");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lightshadow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lightshadow").expect("effect present");
    assert_eq!(eff.id, "lightshadow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lightsweep() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lightsweep").expect("effect present");
    assert_eq!(eff.id, "lightsweep");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_linearrepeat() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("linearrepeat").expect("effect present");
    assert_eq!(eff.id, "linearrepeat");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_linearstreaks() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("linearstreaks").expect("effect present");
    assert_eq!(eff.id, "linearstreaks");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_liquidglass() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("liquidglass").expect("effect present");
    assert_eq!(eff.id, "liquidglass");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_longshadow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("longshadow").expect("effect present");
    assert_eq!(eff.id, "longshadow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lumakey() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lumakey").expect("effect present");
    assert_eq!(eff.id, "lumakey");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_lumastamp() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("lumastamp").expect("effect present");
    assert_eq!(eff.id, "lumastamp");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_magnifybackground() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("magnifybackground").expect("effect present");
    assert_eq!(eff.id, "magnifybackground");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_maskblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("maskblur").expect("effect present");
    assert_eq!(eff.id, "maskblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_mattechoker() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("mattechoker").expect("effect present");
    assert_eq!(eff.id, "mattechoker");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_metaballs() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("metaballs").expect("effect present");
    assert_eq!(eff.id, "metaballs");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_mirror() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("mirror").expect("effect present");
    assert_eq!(eff.id, "mirror");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_monitor3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("monitor3d").expect("effect present");
    assert_eq!(eff.id, "monitor3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_mosaic() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("mosaic").expect("effect present");
    assert_eq!(eff.id, "mosaic");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_motionblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("motionblur").expect("effect present");
    assert_eq!(eff.id, "motionblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_movealongpath() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("movealongpath").expect("effect present");
    assert_eq!(eff.id, "movealongpath");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_newsprint() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("newsprint").expect("effect present");
    assert_eq!(eff.id, "newsprint");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_noise() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("noise").expect("effect present");
    assert_eq!(eff.id, "noise");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_noisedisplace() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("noisedisplace").expect("effect present");
    assert_eq!(eff.id, "noisedisplace");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_objecttrack() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("objecttrack").expect("effect present");
    assert_eq!(eff.id, "objecttrack");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_octahedron() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("octahedron").expect("effect present");
    assert_eq!(eff.id, "octahedron");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_offset() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("offset").expect("effect present");
    assert_eq!(eff.id, "offset");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ominodiffusion() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ominodiffusion").expect("effect present");
    assert_eq!(eff.id, "ominodiffusion");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ominoglass() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ominoglass").expect("effect present");
    assert_eq!(eff.id, "ominoglass");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_oscillate() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("oscillate").expect("effect present");
    assert_eq!(eff.id, "oscillate");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_outline() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("outline").expect("effect present");
    assert_eq!(eff.id, "outline");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pagecurl() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pagecurl").expect("effect present");
    assert_eq!(eff.id, "pagecurl");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_palettemap() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("palettemap").expect("effect present");
    assert_eq!(eff.id, "palettemap");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_parenthelper() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("parenthelper").expect("effect present");
    assert_eq!(eff.id, "parenthelper");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_particles() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("particles").expect("effect present");
    assert_eq!(eff.id, "particles");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_phone3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("phone3d").expect("effect present");
    assert_eq!(eff.id, "phone3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pixelate() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pixelate").expect("effect present");
    assert_eq!(eff.id, "pixelate");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pixelsort() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pixelsort").expect("effect present");
    assert_eq!(eff.id, "pixelsort");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pixeltiles() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pixeltiles").expect("effect present");
    assert_eq!(eff.id, "pixeltiles");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_polar() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("polar").expect("effect present");
    assert_eq!(eff.id, "polar");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_polardisplacement() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("polardisplacement").expect("effect present");
    assert_eq!(eff.id, "polardisplacement");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_popcorn() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("popcorn").expect("effect present");
    assert_eq!(eff.id, "popcorn");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_posterize() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("posterize").expect("effect present");
    assert_eq!(eff.id, "posterize");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pulseopacity() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pulseopacity").expect("effect present");
    assert_eq!(eff.id, "pulseopacity");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pulsesize() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pulsesize").expect("effect present");
    assert_eq!(eff.id, "pulsesize");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_puppet() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("puppet").expect("effect present");
    assert_eq!(eff.id, "puppet");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_pyramid() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("pyramid").expect("effect present");
    assert_eq!(eff.id, "pyramid");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_quickshake() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("quickshake").expect("effect present");
    assert_eq!(eff.id, "quickshake");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_radialblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("radialblur").expect("effect present");
    assert_eq!(eff.id, "radialblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_radialrays() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("radialrays").expect("effect present");
    assert_eq!(eff.id, "radialrays");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_radialrepeat() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("radialrepeat").expect("effect present");
    assert_eq!(eff.id, "radialrepeat");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_radialshadow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("radialshadow").expect("effect present");
    assert_eq!(eff.id, "radialshadow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_radialwipe() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("radialwipe").expect("effect present");
    assert_eq!(eff.id, "radialwipe");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_randomdisplace() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("randomdisplace").expect("effect present");
    assert_eq!(eff.id, "randomdisplace");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_randomjitter() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("randomjitter").expect("effect present");
    assert_eq!(eff.id, "randomjitter");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_rasterextrude() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("rasterextrude").expect("effect present");
    assert_eq!(eff.id, "rasterextrude");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_rastertransform() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("rastertransform").expect("effect present");
    assert_eq!(eff.id, "rastertransform");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_rays() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("rays").expect("effect present");
    assert_eq!(eff.id, "rays");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_reorient360() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("reorient360").expect("effect present");
    assert_eq!(eff.id, "reorient360");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_repeat() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("repeat").expect("effect present");
    assert_eq!(eff.id, "repeat");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_repeatalongpath() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("repeatalongpath").expect("effect present");
    assert_eq!(eff.id, "repeatalongpath");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_replacecolor() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("replacecolor").expect("effect present");
    assert_eq!(eff.id, "replacecolor");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_retrodither() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("retrodither").expect("effect present");
    assert_eq!(eff.id, "retrodither");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_rgbsplit() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("rgbsplit").expect("effect present");
    assert_eq!(eff.id, "rgbsplit");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ribbon() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ribbon").expect("effect present");
    assert_eq!(eff.id, "ribbon");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ring() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ring").expect("effect present");
    assert_eq!(eff.id, "ring");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_ripple() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("ripple").expect("effect present");
    assert_eq!(eff.id, "ripple");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_roughenedges() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("roughenedges").expect("effect present");
    assert_eq!(eff.id, "roughenedges");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_saturationvibrance() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("saturationvibrance").expect("effect present");
    assert_eq!(eff.id, "saturationvibrance");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_scaleassist() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("scaleassist").expect("effect present");
    assert_eq!(eff.id, "scaleassist");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_scanlines() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("scanlines").expect("effect present");
    assert_eq!(eff.id, "scanlines");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_scatter3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("scatter3d").expect("effect present");
    assert_eq!(eff.id, "scatter3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_scatterfield() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("scatterfield").expect("effect present");
    assert_eq!(eff.id, "scatterfield");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_scatterrepeat() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("scatterrepeat").expect("effect present");
    assert_eq!(eff.id, "scatterrepeat");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_sepia() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("sepia").expect("effect present");
    assert_eq!(eff.id, "sepia");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_sharpen() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("sharpen").expect("effect present");
    assert_eq!(eff.id, "sharpen");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_shutterblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("shutterblur").expect("effect present");
    assert_eq!(eff.id, "shutterblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_simplestarfield() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("simplestarfield").expect("effect present");
    assert_eq!(eff.id, "simplestarfield");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_smear() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("smear").expect("effect present");
    assert_eq!(eff.id, "smear");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_smoothbevel() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("smoothbevel").expect("effect present");
    assert_eq!(eff.id, "smoothbevel");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_smoothedges() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("smoothedges").expect("effect present");
    assert_eq!(eff.id, "smoothedges");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_softglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("softglow").expect("effect present");
    assert_eq!(eff.id, "softglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_solid() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("solid").expect("effect present");
    assert_eq!(eff.id, "solid");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_solidmatte() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("solidmatte").expect("effect present");
    assert_eq!(eff.id, "solidmatte");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spectralmap() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spectralmap").expect("effect present");
    assert_eq!(eff.id, "spectralmap");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spherize() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spherize").expect("effect present");
    assert_eq!(eff.id, "spherize");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spillclean() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spillclean").expect("effect present");
    assert_eq!(eff.id, "spillclean");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spin() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spin").expect("effect present");
    assert_eq!(eff.id, "spin");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spinblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spinblur").expect("effect present");
    assert_eq!(eff.id, "spinblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spinstreaks() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spinstreaks").expect("effect present");
    assert_eq!(eff.id, "spinstreaks");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_splittone() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("splittone").expect("effect present");
    assert_eq!(eff.id, "splittone");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spotcolor() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spotcolor").expect("effect present");
    assert_eq!(eff.id, "spotcolor");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spritecontroller() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spritecontroller").expect("effect present");
    assert_eq!(eff.id, "spritecontroller");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_spritecorruption() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("spritecorruption").expect("effect present");
    assert_eq!(eff.id, "spritecorruption");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_squeeze() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("squeeze").expect("effect present");
    assert_eq!(eff.id, "squeeze");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_stabilizer() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("stabilizer").expect("effect present");
    assert_eq!(eff.id, "stabilizer");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_star() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("star").expect("effect present");
    assert_eq!(eff.id, "star");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_starfield() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("starfield").expect("effect present");
    assert_eq!(eff.id, "starfield");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_starpolyhedron() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("starpolyhedron").expect("effect present");
    assert_eq!(eff.id, "starpolyhedron");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_starprism() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("starprism").expect("effect present");
    assert_eq!(eff.id, "starprism");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_static() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("static").expect("effect present");
    assert_eq!(eff.id, "static");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_streakstrips() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("streakstrips").expect("effect present");
    assert_eq!(eff.id, "streakstrips");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_stretch() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("stretch").expect("effect present");
    assert_eq!(eff.id, "stretch");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_stretchaxis() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("stretchaxis").expect("effect present");
    assert_eq!(eff.id, "stretchaxis");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_stripes() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("stripes").expect("effect present");
    assert_eq!(eff.id, "stripes");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_strokecolor() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("strokecolor").expect("effect present");
    assert_eq!(eff.id, "strokecolor");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_stroketaper() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("stroketaper").expect("effect present");
    assert_eq!(eff.id, "stroketaper");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_swing() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("swing").expect("effect present");
    assert_eq!(eff.id, "swing");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tablet3d() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tablet3d").expect("effect present");
    assert_eq!(eff.id, "tablet3d");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_temperature() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("temperature").expect("effect present");
    assert_eq!(eff.id, "temperature");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textblips() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textblips").expect("effect present");
    assert_eq!(eff.id, "textblips");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textpath() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textpath").expect("effect present");
    assert_eq!(eff.id, "textpath");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textphysics() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textphysics").expect("effect present");
    assert_eq!(eff.id, "textphysics");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textprogress() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textprogress").expect("effect present");
    assert_eq!(eff.id, "textprogress");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textrandomizer() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textrandomizer").expect("effect present");
    assert_eq!(eff.id, "textrandomizer");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textshake() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textshake").expect("effect present");
    assert_eq!(eff.id, "textshake");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_textspacing() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("textspacing").expect("effect present");
    assert_eq!(eff.id, "textspacing");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_texttransform() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("texttransform").expect("effect present");
    assert_eq!(eff.id, "texttransform");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_threshold() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("threshold").expect("effect present");
    assert_eq!(eff.id, "threshold");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tile() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tile").expect("effect present");
    assert_eq!(eff.id, "tile");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tilerotate() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tilerotate").expect("effect present");
    assert_eq!(eff.id, "tilerotate");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tiles() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tiles").expect("effect present");
    assert_eq!(eff.id, "tiles");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tileshift() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tileshift").expect("effect present");
    assert_eq!(eff.id, "tileshift");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_timecode() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("timecode").expect("effect present");
    assert_eq!(eff.id, "timecode");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_timequant() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("timequant").expect("effect present");
    assert_eq!(eff.id, "timequant");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_timeslice() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("timeslice").expect("effect present");
    assert_eq!(eff.id, "timeslice");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tint() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tint").expect("effect present");
    assert_eq!(eff.id, "tint");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_torus() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("torus").expect("effect present");
    assert_eq!(eff.id, "torus");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_tunnel() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("tunnel").expect("effect present");
    assert_eq!(eff.id, "tunnel");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_turbulence() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("turbulence").expect("effect present");
    assert_eq!(eff.id, "turbulence");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_turbulentdisplace() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("turbulentdisplace").expect("effect present");
    assert_eq!(eff.id, "turbulentdisplace");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_twirl() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("twirl").expect("effect present");
    assert_eq!(eff.id, "twirl");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_unsharpmask() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("unsharpmask").expect("effect present");
    assert_eq!(eff.id, "unsharpmask");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_vaporize() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("vaporize").expect("effect present");
    assert_eq!(eff.id, "vaporize");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_vhs() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("vhs").expect("effect present");
    assert_eq!(eff.id, "vhs");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_videofeedback() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("videofeedback").expect("effect present");
    assert_eq!(eff.id, "videofeedback");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_viewer360() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("viewer360").expect("effect present");
    assert_eq!(eff.id, "viewer360");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_vignette() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("vignette").expect("effect present");
    assert_eq!(eff.id, "vignette");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_volumetricclouds() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("volumetricclouds").expect("effect present");
    assert_eq!(eff.id, "volumetricclouds");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_voronoicells() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("voronoicells").expect("effect present");
    assert_eq!(eff.id, "voronoicells");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_vortexblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("vortexblur").expect("effect present");
    assert_eq!(eff.id, "vortexblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_warmglow() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("warmglow").expect("effect present");
    assert_eq!(eff.id, "warmglow");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_warpblur() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("warpblur").expect("effect present");
    assert_eq!(eff.id, "warpblur");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_wavewarp() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("wavewarp").expect("effect present");
    assert_eq!(eff.id, "wavewarp");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_wipe() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("wipe").expect("effect present");
    assert_eq!(eff.id, "wipe");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}

#[test]
fn effect_catalog_zoomstreaks() {
    let catalog = EffectCatalog::load_dir(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/effects"),
    )
    .unwrap();
    let eff = catalog.find("zoomstreaks").expect("effect present");
    assert_eq!(eff.id, "zoomstreaks");
    assert!(!eff.name.trim().is_empty());
    assert!(!eff.category.trim().is_empty());
    for param in &eff.params {
        assert!(!param.id.trim().is_empty());
        assert!(!param.label.trim().is_empty());
        assert!(!param.kind.trim().is_empty());
    }
}
