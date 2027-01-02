//! SVG / CSS `transform` attribute parser composing column-major [`Mat3`] values.

use crate::math2d::Mat3;

/// Parses an SVG/CSS transform string such as `"translate(10,20) rotate(45) scale(2)"`.
pub fn parse_svg_transform(input: &str) -> Mat3 {
    let mut acc = Mat3::IDENTITY;
    let mut rest = input.trim();

    while !rest.is_empty() {
        let Some(open) = rest.find('(') else {
            break;
        };
        let Some(close_rel) = rest[open..].find(')') else {
            break;
        };
        let fn_name = rest[..open].trim().to_ascii_lowercase();
        let args_str = &rest[open + 1..open + close_rel];
        let args: Vec<f32> = args_str
            .split(|c: char| c == ',' || c.is_ascii_whitespace())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .collect();

        let step = match fn_name.as_str() {
            "translate" => {
                let tx = args.first().copied().unwrap_or(0.0);
                let ty = args.get(1).copied().unwrap_or(0.0);
                Mat3::translate(tx, ty)
            }
            "translatex" => Mat3::translate(args.first().copied().unwrap_or(0.0), 0.0),
            "translatey" => Mat3::translate(0.0, args.first().copied().unwrap_or(0.0)),
            "scale" => {
                let sx = args.first().copied().unwrap_or(1.0);
                let sy = args.get(1).copied().unwrap_or(sx);
                Mat3::scale(sx, sy)
            }
            "scalex" => Mat3::scale(args.first().copied().unwrap_or(1.0), 1.0),
            "scaley" => Mat3::scale(1.0, args.first().copied().unwrap_or(1.0)),
            "rotate" => {
                let deg = args.first().copied().unwrap_or(0.0);
                let rot = Mat3::rotate(deg.to_radians());
                if args.len() >= 3 {
                    let cx = args[1];
                    let cy = args[2];
                    Mat3::translate(cx, cy)
                        .mul(rot)
                        .mul(Mat3::translate(-cx, -cy))
                } else {
                    rot
                }
            }
            "skewx" => {
                let deg = args.first().copied().unwrap_or(0.0).clamp(-85.0, 85.0);
                Mat3::skew(deg.to_radians(), 0.0)
            }
            "skewy" => {
                let deg = args.first().copied().unwrap_or(0.0).clamp(-85.0, 85.0);
                Mat3::skew(0.0, deg.to_radians())
            }
            "matrix" if args.len() >= 6 => Mat3 {
                m: [args[0], args[1], args[2], args[3], args[4], args[5]],
            },
            _ => Mat3::IDENTITY,
        };
        acc = acc.mul(step);
        rest = rest[open + close_rel + 1..].trim();
    }
    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_translate_scale_and_matrix() {
        let m = parse_svg_transform("translate(10, 20) scale(2, 3)");
        assert!((m.m[0] - 2.0).abs() < 1e-4);
        assert!((m.m[3] - 3.0).abs() < 1e-4);
        assert!((m.m[4] - 10.0).abs() < 1e-4);
        assert!((m.m[5] - 20.0).abs() < 1e-4);
        let raw = parse_svg_transform("matrix(1 0 0 1 5 7)");
        assert_eq!(raw.m[4], 5.0);
        assert_eq!(raw.m[5], 7.0);
    }
}
