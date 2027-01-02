//! `am-fla` — `.fla` archive and After Effects JSON importers producing [`am_core::Scene`].

pub mod ae_keyframes;
pub mod aep;
pub mod fla;
pub mod fla_symbols;
pub mod svg_path_conv;

pub use aep::{import_ae_json, AeLayer, AeProjectJson};
pub use fla::{parse_dom_document, parse_fla_archive, FlaDocument, FlaLayer};

pub mod prelude {
    pub use crate::{
        import_ae_json, parse_dom_document, parse_fla_archive, AeLayer, AeProjectJson, FlaDocument,
        FlaLayer,
    };
}
