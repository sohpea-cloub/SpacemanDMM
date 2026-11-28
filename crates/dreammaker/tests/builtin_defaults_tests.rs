extern crate dreammaker as dm;

use dm::constants::Constant;
use dm::objtree::ObjectTree;
use dm::{Context, Parser, Preprocessor};

enum Value {
    Null,
    Num(f32),
    Str(&'static str),
}

/// Built-in var defaults observed across five BYOND builds from 515.1637
/// to 516.1689.
///
/// For most rows, DreamMaker's compile-time value (`type::var`) and
/// runtime value (`initial()`) agree. For `override` and
/// `animate_movement` on some types, `initial()` returns `null` because
/// each instance sets the value, so the row holds the compile-time value.
/// `icon_w` and `icon_z` exist only on the three BYOND 516 builds.
const DEFAULTS: &[(&str, &str, Value)] = &[
    ("/area", "mouse_drag_pointer", Value::Null),
    ("/area", "mouse_over_pointer", Value::Null),
    ("/area", "override", Value::Num(0.0)),
    ("/atom", "layer", Value::Num(2.0)),
    ("/atom", "mouse_drag_pointer", Value::Null),
    ("/atom", "mouse_over_pointer", Value::Null),
    ("/atom", "override", Value::Num(0.0)),
    ("/atom/movable", "bounds", Value::Str("32,32")),
    ("/atom/movable", "layer", Value::Num(3.0)),
    ("/atom/movable", "mouse_drag_pointer", Value::Null),
    ("/atom/movable", "mouse_over_pointer", Value::Null),
    ("/atom/movable", "override", Value::Num(0.0)),
    ("/atom/movable", "pixel_step_size", Value::Num(0.0)),
    ("/icon", "icon", Value::Null),
    ("/image", "animate_movement", Value::Num(1.0)),
    ("/image", "density", Value::Num(0.0)),
    ("/image", "gender", Value::Str("neuter")),
    ("/image", "glide_size", Value::Num(0.0)),
    ("/image", "icon_w", Value::Num(0.0)),
    ("/image", "icon_z", Value::Num(0.0)),
    ("/image", "infra_luminosity", Value::Num(0.0)),
    ("/image", "invisibility", Value::Num(0.0)),
    ("/image", "luminosity", Value::Num(0.0)),
    ("/image", "maptext_x", Value::Num(0.0)),
    ("/image", "maptext_y", Value::Num(0.0)),
    ("/image", "mouse_drop_zone", Value::Num(0.0)),
    ("/image", "mouse_opacity", Value::Num(1.0)),
    ("/image", "opacity", Value::Num(0.0)),
    ("/image", "override", Value::Num(0.0)),
    ("/image", "pixel_step_size", Value::Num(0.0)),
    ("/image", "pixel_w", Value::Num(0.0)),
    ("/image", "pixel_x", Value::Num(0.0)),
    ("/image", "pixel_y", Value::Num(0.0)),
    ("/image", "pixel_z", Value::Num(0.0)),
    ("/image", "plane", Value::Num(-32767.0)),
    ("/matrix", "a", Value::Num(1.0)),
    ("/matrix", "b", Value::Num(0.0)),
    ("/matrix", "c", Value::Num(0.0)),
    ("/matrix", "d", Value::Num(0.0)),
    ("/matrix", "e", Value::Num(1.0)),
    ("/matrix", "f", Value::Num(0.0)),
    ("/mob", "bounds", Value::Str("32,32")),
    ("/mob", "density", Value::Num(1.0)),
    ("/mob", "mouse_drag_pointer", Value::Null),
    ("/mob", "mouse_over_pointer", Value::Null),
    ("/mob", "override", Value::Num(0.0)),
    ("/mob", "pixel_step_size", Value::Num(0.0)),
    ("/mob", "see_infrared", Value::Num(0.0)),
    ("/mob", "see_invisible", Value::Num(0.0)),
    ("/mob", "sight", Value::Num(0.0)),
    ("/mutable_appearance", "animate_movement", Value::Num(1.0)),
    ("/mutable_appearance", "density", Value::Num(0.0)),
    ("/mutable_appearance", "gender", Value::Str("neuter")),
    ("/mutable_appearance", "glide_size", Value::Num(0.0)),
    ("/mutable_appearance", "icon_w", Value::Num(0.0)),
    ("/mutable_appearance", "icon_z", Value::Num(0.0)),
    ("/mutable_appearance", "infra_luminosity", Value::Num(0.0)),
    ("/mutable_appearance", "invisibility", Value::Num(0.0)),
    ("/mutable_appearance", "luminosity", Value::Num(0.0)),
    ("/mutable_appearance", "maptext_x", Value::Num(0.0)),
    ("/mutable_appearance", "maptext_y", Value::Num(0.0)),
    ("/mutable_appearance", "mouse_drop_zone", Value::Num(0.0)),
    ("/mutable_appearance", "mouse_opacity", Value::Num(1.0)),
    ("/mutable_appearance", "opacity", Value::Num(0.0)),
    ("/mutable_appearance", "override", Value::Num(0.0)),
    ("/mutable_appearance", "pixel_step_size", Value::Num(0.0)),
    ("/mutable_appearance", "pixel_w", Value::Num(0.0)),
    ("/mutable_appearance", "pixel_x", Value::Num(0.0)),
    ("/mutable_appearance", "pixel_y", Value::Num(0.0)),
    ("/mutable_appearance", "pixel_z", Value::Num(0.0)),
    ("/mutable_appearance", "plane", Value::Num(-32767.0)),
    ("/obj", "bounds", Value::Str("32,32")),
    ("/obj", "mouse_drag_pointer", Value::Null),
    ("/obj", "mouse_over_pointer", Value::Null),
    ("/obj", "override", Value::Num(0.0)),
    ("/obj", "pixel_step_size", Value::Num(0.0)),
    ("/particles", "bound1", Value::Num(-1000.0)),
    ("/particles", "bound2", Value::Num(1000.0)),
    ("/particles", "count", Value::Num(100.0)),
    ("/particles", "height", Value::Num(100.0)),
    ("/particles", "spawning", Value::Num(1.0)),
    ("/particles", "width", Value::Num(100.0)),
    ("/sound", "offset", Value::Null),
    ("/sound", "pitch", Value::Null),
    ("/turf", "mouse_drag_pointer", Value::Null),
    ("/turf", "mouse_over_pointer", Value::Null),
    ("/turf", "override", Value::Num(0.0)),
];

#[test]
fn builtin_defaults_match_dreammaker() {
    let tree = empty_environment();
    let mut wrong = Vec::new();
    for (ty, var, expected) in DEFAULTS {
        let found = tree
            .find(ty)
            .unwrap_or_else(|| panic!("no type {ty}"))
            .get_value(var)
            .unwrap_or_else(|| panic!("no var {ty}/{var}"))
            .constant
            .as_ref();
        let matches = match (expected, found) {
            (Value::Null, None | Some(Constant::Null(_))) => true,
            (Value::Num(n), Some(Constant::Float(f))) => n == f,
            (Value::Str(s), Some(Constant::String(found))) => *s == found.as_str(),
            _ => false,
        };
        if !matches {
            wrong.push(format!(
                "{ty}/{var}: expected {}, found {found:?}",
                describe(expected)
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

fn empty_environment() -> ObjectTree {
    let context = Context::default();
    let pp = Preprocessor::from_buffer(&context, "test.dm".into(), "");
    Parser::new(&context, pp).parse_object_tree()
}

fn describe(value: &Value) -> String {
    match value {
        Value::Null => "null".to_owned(),
        Value::Num(n) => n.to_string(),
        Value::Str(s) => format!("{s:?}"),
    }
}
