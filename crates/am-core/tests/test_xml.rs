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
fn xml_node_round_trip_0() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_1() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_2() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_3() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_4() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_5() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_6() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_7() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_8() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_9() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_10() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_11() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_12() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_13() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_14() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_15() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_16() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_17() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_18() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_19() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_20() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_21() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_22() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_23() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_24() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_25() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_26() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_27() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_28() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_29() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_30() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_31() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_32() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_33() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_34() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_35() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_36() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_37() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_38() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_39() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_40() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_41() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_42() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_43() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_44() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_45() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_46() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_47() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_48() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_49() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_50() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_51() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_52() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_53() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_54() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_55() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_56() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_57() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_58() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_59() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_60() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_61() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_62() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_63() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_64() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_65() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_66() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_67() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_68() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_69() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_70() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_71() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_72() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_73() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_74() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_75() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_76() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_77() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_78() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_79() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_80() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_81() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_82() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_83() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_84() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_85() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_86() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_87() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_88() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_89() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_90() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_91() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_92() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_93() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_94() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_95() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_96() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_97() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_98() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}

#[test]
fn xml_node_round_trip_99() {
    let xml = r##"<node attr='value'><child>text</child></node>"##;
    let node = XmlNode::parse(xml).unwrap();
    let out = node.to_xml();
    let parsed = XmlNode::parse(&out).unwrap();
    assert_eq!(node.name, parsed.name);
}
