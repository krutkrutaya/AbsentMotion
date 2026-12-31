use am_core::Scene;
use am_render::render_scene_skia;

#[test]
fn shape_render_case_0000() {
    let mut scene = Scene::new("r0", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF102030);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 16).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 32).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 48).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0001() {
    let mut scene = Scene::new("r1", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF192A3B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 25).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 42).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 59).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0002() {
    let mut scene = Scene::new("r2", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF223446);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 34).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 52).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 70).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0003() {
    let mut scene = Scene::new("r3", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF2B3E51);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 43).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 62).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 81).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0004() {
    let mut scene = Scene::new("r4", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF34485C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 52).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 72).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 92).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0005() {
    let mut scene = Scene::new("r5", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF3D5267);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 61).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 82).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 103).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0006() {
    let mut scene = Scene::new("r6", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF465C72);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 70).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 92).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 114).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0007() {
    let mut scene = Scene::new("r7", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF4F667D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 79).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 102).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 125).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0008() {
    let mut scene = Scene::new("r8", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF587088);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 88).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 112).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 136).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0009() {
    let mut scene = Scene::new("r9", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF617A93);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 97).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 122).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 147).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0010() {
    let mut scene = Scene::new("r10", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF6A849E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 106).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 132).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 158).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0011() {
    let mut scene = Scene::new("r11", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF738EA9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 115).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 142).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 169).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0012() {
    let mut scene = Scene::new("r12", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF7C98B4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 124).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 152).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 180).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0013() {
    let mut scene = Scene::new("r13", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF85A2BF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 133).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 162).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 191).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0014() {
    let mut scene = Scene::new("r14", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF8EACCA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 142).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 172).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 202).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0015() {
    let mut scene = Scene::new("r15", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF97B6D5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 151).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 182).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 213).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0016() {
    let mut scene = Scene::new("r16", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFA0C0E0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 160).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 192).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 224).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0017() {
    let mut scene = Scene::new("r17", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFA9CAEB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 169).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 202).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 235).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0018() {
    let mut scene = Scene::new("r18", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFB2D4F6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 178).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 212).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 246).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0019() {
    let mut scene = Scene::new("r19", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFBBDF01);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 187).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 223).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 1).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0020() {
    let mut scene = Scene::new("r20", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFC4E90C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 196).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 233).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 12).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0021() {
    let mut scene = Scene::new("r21", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFCDF317);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 205).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 243).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 23).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0022() {
    let mut scene = Scene::new("r22", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFD6FD22);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 214).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 253).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 34).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0023() {
    let mut scene = Scene::new("r23", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFE0072D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 224).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 7).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 45).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0024() {
    let mut scene = Scene::new("r24", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFE91138);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 233).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 17).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 56).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0025() {
    let mut scene = Scene::new("r25", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFF21B43);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 242).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 27).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 67).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0026() {
    let mut scene = Scene::new("r26", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFFB254E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 251).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 37).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 78).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0027() {
    let mut scene = Scene::new("r27", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF042F59);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 4).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 47).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 89).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0028() {
    let mut scene = Scene::new("r28", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF0D3964);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 13).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 57).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 100).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0029() {
    let mut scene = Scene::new("r29", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF16436F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 22).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 67).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 111).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0030() {
    let mut scene = Scene::new("r30", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF1F4D7A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 31).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 77).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 122).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0031() {
    let mut scene = Scene::new("r31", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF285785);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 40).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 87).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 133).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0032() {
    let mut scene = Scene::new("r32", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF316190);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 49).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 97).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 144).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0033() {
    let mut scene = Scene::new("r33", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF3A6B9B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 58).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 107).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 155).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0034() {
    let mut scene = Scene::new("r34", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF4375A6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 67).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 117).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 166).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0035() {
    let mut scene = Scene::new("r35", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF4C7FB1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 76).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 127).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 177).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0036() {
    let mut scene = Scene::new("r36", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF5589BC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 85).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 137).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 188).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0037() {
    let mut scene = Scene::new("r37", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF5E93C7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 94).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 147).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 199).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0038() {
    let mut scene = Scene::new("r38", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF679DD2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 103).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 157).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 210).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0039() {
    let mut scene = Scene::new("r39", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF70A7DD);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 112).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 167).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 221).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0040() {
    let mut scene = Scene::new("r40", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF79B1E8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 121).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 177).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 232).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0041() {
    let mut scene = Scene::new("r41", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF82BBF3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 130).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 187).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 243).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0042() {
    let mut scene = Scene::new("r42", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF8BC5FE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 139).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 197).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 254).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0043() {
    let mut scene = Scene::new("r43", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF94D009);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 148).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 208).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 9).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0044() {
    let mut scene = Scene::new("r44", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF9DDA14);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 157).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 218).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 20).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0045() {
    let mut scene = Scene::new("r45", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFA6E41F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 166).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 228).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 31).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0046() {
    let mut scene = Scene::new("r46", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFAFEE2A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 175).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 238).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 42).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0047() {
    let mut scene = Scene::new("r47", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFB8F835);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 184).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 248).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 53).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0048() {
    let mut scene = Scene::new("r48", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFC20240);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 194).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 2).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 64).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0049() {
    let mut scene = Scene::new("r49", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFCB0C4B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 203).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 12).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 75).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0050() {
    let mut scene = Scene::new("r50", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFD41656);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 212).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 22).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 86).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0051() {
    let mut scene = Scene::new("r51", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFDD2061);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 221).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 32).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 97).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0052() {
    let mut scene = Scene::new("r52", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFE62A6C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 230).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 42).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 108).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0053() {
    let mut scene = Scene::new("r53", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFEF3477);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 239).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 52).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 119).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0054() {
    let mut scene = Scene::new("r54", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFF83E82);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 248).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 62).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 130).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0055() {
    let mut scene = Scene::new("r55", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF01488D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 1).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 72).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 141).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0056() {
    let mut scene = Scene::new("r56", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF0A5298);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 10).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 82).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 152).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0057() {
    let mut scene = Scene::new("r57", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF135CA3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 19).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 92).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 163).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0058() {
    let mut scene = Scene::new("r58", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF1C66AE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 28).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 102).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 174).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0059() {
    let mut scene = Scene::new("r59", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF2570B9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 37).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 112).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 185).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0060() {
    let mut scene = Scene::new("r60", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF2E7AC4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 46).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 122).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 196).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0061() {
    let mut scene = Scene::new("r61", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF3784CF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 55).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 132).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 207).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0062() {
    let mut scene = Scene::new("r62", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF408EDA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 64).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 142).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 218).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0063() {
    let mut scene = Scene::new("r63", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF4998E5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 73).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 152).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 229).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0064() {
    let mut scene = Scene::new("r64", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF52A2F0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 82).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 162).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 240).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0065() {
    let mut scene = Scene::new("r65", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF5BACFB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 91).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 172).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 251).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0066() {
    let mut scene = Scene::new("r66", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF64B706);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 100).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 183).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 6).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0067() {
    let mut scene = Scene::new("r67", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF6DC111);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 109).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 193).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 17).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0068() {
    let mut scene = Scene::new("r68", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF76CB1C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 118).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 203).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 28).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0069() {
    let mut scene = Scene::new("r69", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF7FD527);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 127).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 213).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 39).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0070() {
    let mut scene = Scene::new("r70", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF88DF32);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 136).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 223).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 50).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0071() {
    let mut scene = Scene::new("r71", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF91E93D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 145).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 233).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 61).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0072() {
    let mut scene = Scene::new("r72", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF9AF348);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 154).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 243).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 72).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0073() {
    let mut scene = Scene::new("r73", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFA3FD53);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 163).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 253).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 83).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0074() {
    let mut scene = Scene::new("r74", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFAD075E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 173).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 7).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 94).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0075() {
    let mut scene = Scene::new("r75", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFB61169);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 182).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 17).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 105).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0076() {
    let mut scene = Scene::new("r76", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFBF1B74);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 191).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 27).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 116).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0077() {
    let mut scene = Scene::new("r77", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFC8257F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 200).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 37).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 127).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0078() {
    let mut scene = Scene::new("r78", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFD12F8A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 209).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 47).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 138).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0079() {
    let mut scene = Scene::new("r79", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFDA3995);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 218).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 57).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 149).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0080() {
    let mut scene = Scene::new("r80", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFE343A0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 227).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 67).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 160).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0081() {
    let mut scene = Scene::new("r81", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFEC4DAB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 236).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 77).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 171).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0082() {
    let mut scene = Scene::new("r82", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFF557B6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 245).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 87).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 182).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0083() {
    let mut scene = Scene::new("r83", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFFE61C1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 254).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 97).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 193).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0084() {
    let mut scene = Scene::new("r84", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF076BCC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 7).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 107).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 204).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0085() {
    let mut scene = Scene::new("r85", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF1075D7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 16).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 117).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 215).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0086() {
    let mut scene = Scene::new("r86", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF197FE2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 25).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 127).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 226).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0087() {
    let mut scene = Scene::new("r87", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF2289ED);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 34).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 137).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 237).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0088() {
    let mut scene = Scene::new("r88", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF2B93F8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 43).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 147).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 248).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0089() {
    let mut scene = Scene::new("r89", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF349E03);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 52).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 158).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 3).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0090() {
    let mut scene = Scene::new("r90", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF3DA80E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 61).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 168).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 14).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0091() {
    let mut scene = Scene::new("r91", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF46B219);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 70).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 178).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 25).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0092() {
    let mut scene = Scene::new("r92", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF4FBC24);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 79).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 188).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 36).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0093() {
    let mut scene = Scene::new("r93", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF58C62F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 88).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 198).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 47).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0094() {
    let mut scene = Scene::new("r94", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF61D03A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 97).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 208).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 58).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0095() {
    let mut scene = Scene::new("r95", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF6ADA45);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 106).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 218).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 69).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0096() {
    let mut scene = Scene::new("r96", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF73E450);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 115).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 228).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 80).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0097() {
    let mut scene = Scene::new("r97", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF7CEE5B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 124).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 238).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 91).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0098() {
    let mut scene = Scene::new("r98", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF85F866);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 133).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 248).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 102).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0099() {
    let mut scene = Scene::new("r99", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF8F0271);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 143).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 2).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 113).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0100() {
    let mut scene = Scene::new("r100", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF980C7C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 152).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 12).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 124).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0101() {
    let mut scene = Scene::new("r101", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFA11687);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 161).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 22).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 135).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0102() {
    let mut scene = Scene::new("r102", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFAA2092);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 170).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 32).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 146).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0103() {
    let mut scene = Scene::new("r103", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFB32A9D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 179).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 42).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 157).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0104() {
    let mut scene = Scene::new("r104", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFBC34A8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 188).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 52).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 168).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0105() {
    let mut scene = Scene::new("r105", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFC53EB3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 197).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 62).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 179).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0106() {
    let mut scene = Scene::new("r106", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFCE48BE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 206).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 72).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 190).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0107() {
    let mut scene = Scene::new("r107", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFD752C9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 215).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 82).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 201).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0108() {
    let mut scene = Scene::new("r108", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFE05CD4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 224).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 92).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 212).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0109() {
    let mut scene = Scene::new("r109", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFE966DF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 233).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 102).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 223).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0110() {
    let mut scene = Scene::new("r110", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFF270EA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 242).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 112).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 234).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0111() {
    let mut scene = Scene::new("r111", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFFB7AF5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 251).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 122).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 245).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0112() {
    let mut scene = Scene::new("r112", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF048500);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 4).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 133).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 0).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0113() {
    let mut scene = Scene::new("r113", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF0D8F0B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 13).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 143).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 11).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0114() {
    let mut scene = Scene::new("r114", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF169916);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 22).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 153).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 22).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0115() {
    let mut scene = Scene::new("r115", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF1FA321);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 31).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 163).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 33).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0116() {
    let mut scene = Scene::new("r116", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF28AD2C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 40).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 173).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 44).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0117() {
    let mut scene = Scene::new("r117", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF31B737);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 49).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 183).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 55).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0118() {
    let mut scene = Scene::new("r118", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF3AC142);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 58).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 193).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 66).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0119() {
    let mut scene = Scene::new("r119", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF43CB4D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 67).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 203).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 77).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0120() {
    let mut scene = Scene::new("r120", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF4CD558);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 76).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 213).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 88).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0121() {
    let mut scene = Scene::new("r121", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF55DF63);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 85).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 223).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 99).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0122() {
    let mut scene = Scene::new("r122", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF5EE96E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 94).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 233).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 110).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0123() {
    let mut scene = Scene::new("r123", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF67F379);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 103).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 243).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 121).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0124() {
    let mut scene = Scene::new("r124", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF70FD84);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 112).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 253).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 132).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0125() {
    let mut scene = Scene::new("r125", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF7A078F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 122).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 7).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 143).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0126() {
    let mut scene = Scene::new("r126", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF83119A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 131).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 17).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 154).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0127() {
    let mut scene = Scene::new("r127", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF8C1BA5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 140).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 27).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 165).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0128() {
    let mut scene = Scene::new("r128", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF9525B0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 149).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 37).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 176).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0129() {
    let mut scene = Scene::new("r129", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF9E2FBB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 158).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 47).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 187).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0130() {
    let mut scene = Scene::new("r130", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFA739C6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 167).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 57).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 198).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0131() {
    let mut scene = Scene::new("r131", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFB043D1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 176).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 67).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 209).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0132() {
    let mut scene = Scene::new("r132", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFB94DDC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 185).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 77).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 220).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0133() {
    let mut scene = Scene::new("r133", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFC257E7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 194).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 87).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 231).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0134() {
    let mut scene = Scene::new("r134", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFCB61F2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 203).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 97).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 242).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0135() {
    let mut scene = Scene::new("r135", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFD46BFD);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 212).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 107).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 253).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0136() {
    let mut scene = Scene::new("r136", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFDD7608);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 221).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 118).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 8).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0137() {
    let mut scene = Scene::new("r137", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFE68013);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 230).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 128).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 19).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0138() {
    let mut scene = Scene::new("r138", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFEF8A1E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 239).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 138).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 30).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0139() {
    let mut scene = Scene::new("r139", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFF89429);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 248).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 148).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 41).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0140() {
    let mut scene = Scene::new("r140", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF019E34);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 1).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 158).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 52).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0141() {
    let mut scene = Scene::new("r141", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF0AA83F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 10).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 168).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 63).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0142() {
    let mut scene = Scene::new("r142", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF13B24A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 19).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 178).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 74).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0143() {
    let mut scene = Scene::new("r143", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF1CBC55);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 28).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 188).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 85).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0144() {
    let mut scene = Scene::new("r144", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF25C660);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 37).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 198).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 96).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0145() {
    let mut scene = Scene::new("r145", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF2ED06B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 46).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 208).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 107).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0146() {
    let mut scene = Scene::new("r146", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF37DA76);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 55).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 218).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 118).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0147() {
    let mut scene = Scene::new("r147", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF40E481);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 64).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 228).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 129).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0148() {
    let mut scene = Scene::new("r148", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF49EE8C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 73).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 238).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 140).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0149() {
    let mut scene = Scene::new("r149", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF52F897);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 82).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 248).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 151).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0150() {
    let mut scene = Scene::new("r150", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF5C02A2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 92).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 2).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 162).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0151() {
    let mut scene = Scene::new("r151", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF650CAD);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 101).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 12).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 173).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0152() {
    let mut scene = Scene::new("r152", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF6E16B8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 110).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 22).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 184).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0153() {
    let mut scene = Scene::new("r153", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF7720C3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 119).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 32).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 195).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0154() {
    let mut scene = Scene::new("r154", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF802ACE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 128).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 42).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 206).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0155() {
    let mut scene = Scene::new("r155", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF8934D9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 137).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 52).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 217).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0156() {
    let mut scene = Scene::new("r156", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF923EE4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 146).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 62).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 228).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0157() {
    let mut scene = Scene::new("r157", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF9B48EF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 155).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 72).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 239).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0158() {
    let mut scene = Scene::new("r158", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFA452FA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 164).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 82).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 250).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0159() {
    let mut scene = Scene::new("r159", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFAD5D05);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 173).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 93).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 5).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0160() {
    let mut scene = Scene::new("r160", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFB66710);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 182).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 103).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 16).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0161() {
    let mut scene = Scene::new("r161", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFBF711B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 191).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 113).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 27).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0162() {
    let mut scene = Scene::new("r162", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFC87B26);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 200).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 123).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 38).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0163() {
    let mut scene = Scene::new("r163", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFD18531);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 209).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 133).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 49).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0164() {
    let mut scene = Scene::new("r164", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFDA8F3C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 218).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 143).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 60).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0165() {
    let mut scene = Scene::new("r165", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFE39947);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 227).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 153).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 71).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0166() {
    let mut scene = Scene::new("r166", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFECA352);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 236).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 163).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 82).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0167() {
    let mut scene = Scene::new("r167", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFF5AD5D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 245).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 173).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 93).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0168() {
    let mut scene = Scene::new("r168", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFFEB768);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 254).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 183).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 104).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0169() {
    let mut scene = Scene::new("r169", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF07C173);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 7).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 193).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 115).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0170() {
    let mut scene = Scene::new("r170", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF10CB7E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 16).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 203).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 126).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0171() {
    let mut scene = Scene::new("r171", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF19D589);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 25).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 213).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 137).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0172() {
    let mut scene = Scene::new("r172", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF22DF94);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 34).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 223).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 148).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0173() {
    let mut scene = Scene::new("r173", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF2BE99F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 43).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 233).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 159).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0174() {
    let mut scene = Scene::new("r174", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF34F3AA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 52).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 243).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 170).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0175() {
    let mut scene = Scene::new("r175", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF3DFDB5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 61).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 253).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 181).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0176() {
    let mut scene = Scene::new("r176", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF4707C0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 71).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 7).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 192).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0177() {
    let mut scene = Scene::new("r177", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF5011CB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 80).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 17).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 203).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0178() {
    let mut scene = Scene::new("r178", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF591BD6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 89).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 27).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 214).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0179() {
    let mut scene = Scene::new("r179", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF6225E1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 98).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 37).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 225).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0180() {
    let mut scene = Scene::new("r180", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF6B2FEC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 107).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 47).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 236).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0181() {
    let mut scene = Scene::new("r181", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF7439F7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 116).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 57).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 247).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0182() {
    let mut scene = Scene::new("r182", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF7D4402);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 125).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 68).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 2).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0183() {
    let mut scene = Scene::new("r183", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF864E0D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 134).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 78).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 13).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0184() {
    let mut scene = Scene::new("r184", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF8F5818);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 143).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 88).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 24).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0185() {
    let mut scene = Scene::new("r185", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF986223);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 152).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 98).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 35).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0186() {
    let mut scene = Scene::new("r186", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFA16C2E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 161).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 108).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 46).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0187() {
    let mut scene = Scene::new("r187", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFAA7639);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 170).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 118).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 57).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0188() {
    let mut scene = Scene::new("r188", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFB38044);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 179).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 128).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 68).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0189() {
    let mut scene = Scene::new("r189", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFBC8A4F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 188).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 138).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 79).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0190() {
    let mut scene = Scene::new("r190", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFC5945A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 197).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 148).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 90).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0191() {
    let mut scene = Scene::new("r191", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFCE9E65);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 206).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 158).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 101).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0192() {
    let mut scene = Scene::new("r192", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFD7A870);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 215).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 168).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 112).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0193() {
    let mut scene = Scene::new("r193", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFE0B27B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 224).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 178).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 123).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0194() {
    let mut scene = Scene::new("r194", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFE9BC86);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 233).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 188).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 134).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0195() {
    let mut scene = Scene::new("r195", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFF2C691);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 242).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 198).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 145).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0196() {
    let mut scene = Scene::new("r196", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFFBD09C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 251).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 208).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 156).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0197() {
    let mut scene = Scene::new("r197", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF04DAA7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 4).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 218).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 167).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0198() {
    let mut scene = Scene::new("r198", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF0DE4B2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 13).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 228).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 178).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0199() {
    let mut scene = Scene::new("r199", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF16EEBD);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 22).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 238).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 189).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0200() {
    let mut scene = Scene::new("r200", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF1FF8C8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 31).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 248).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 200).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0201() {
    let mut scene = Scene::new("r201", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF2902D3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 41).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 2).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 211).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0202() {
    let mut scene = Scene::new("r202", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF320CDE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 50).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 12).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 222).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0203() {
    let mut scene = Scene::new("r203", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF3B16E9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 59).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 22).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 233).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0204() {
    let mut scene = Scene::new("r204", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF4420F4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 68).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 32).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 244).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0205() {
    let mut scene = Scene::new("r205", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF4D2AFF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 77).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 42).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 255).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0206() {
    let mut scene = Scene::new("r206", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF56350A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 86).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 53).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 10).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0207() {
    let mut scene = Scene::new("r207", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF5F3F15);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 95).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 63).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 21).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0208() {
    let mut scene = Scene::new("r208", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF684920);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 104).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 73).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 32).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0209() {
    let mut scene = Scene::new("r209", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF71532B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 113).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 83).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 43).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0210() {
    let mut scene = Scene::new("r210", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF7A5D36);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 122).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 93).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 54).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0211() {
    let mut scene = Scene::new("r211", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF836741);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 131).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 103).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 65).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0212() {
    let mut scene = Scene::new("r212", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF8C714C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 140).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 113).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 76).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0213() {
    let mut scene = Scene::new("r213", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF957B57);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 149).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 123).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 87).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0214() {
    let mut scene = Scene::new("r214", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF9E8562);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 158).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 133).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 98).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0215() {
    let mut scene = Scene::new("r215", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFA78F6D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 167).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 143).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 109).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0216() {
    let mut scene = Scene::new("r216", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFB09978);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 176).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 153).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 120).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0217() {
    let mut scene = Scene::new("r217", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFB9A383);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 185).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 163).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 131).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0218() {
    let mut scene = Scene::new("r218", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFC2AD8E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 194).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 173).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 142).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0219() {
    let mut scene = Scene::new("r219", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFCBB799);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 203).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 183).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 153).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0220() {
    let mut scene = Scene::new("r220", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFD4C1A4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 212).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 193).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 164).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0221() {
    let mut scene = Scene::new("r221", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFDDCBAF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 221).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 203).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 175).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0222() {
    let mut scene = Scene::new("r222", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFE6D5BA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 230).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 213).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 186).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0223() {
    let mut scene = Scene::new("r223", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFEFDFC5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 239).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 223).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 197).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0224() {
    let mut scene = Scene::new("r224", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFF8E9D0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 248).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 233).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 208).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0225() {
    let mut scene = Scene::new("r225", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF01F3DB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 1).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 243).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 219).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0226() {
    let mut scene = Scene::new("r226", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF0AFDE6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 10).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 253).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 230).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0227() {
    let mut scene = Scene::new("r227", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF1407F1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 20).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 7).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 241).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0228() {
    let mut scene = Scene::new("r228", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF1D11FC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 29).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 17).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 252).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0229() {
    let mut scene = Scene::new("r229", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF261C07);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 38).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 28).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 7).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0230() {
    let mut scene = Scene::new("r230", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF2F2612);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 47).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 38).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 18).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0231() {
    let mut scene = Scene::new("r231", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF38301D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 56).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 48).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 29).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0232() {
    let mut scene = Scene::new("r232", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF413A28);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 65).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 58).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 40).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0233() {
    let mut scene = Scene::new("r233", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF4A4433);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 74).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 68).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 51).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0234() {
    let mut scene = Scene::new("r234", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF534E3E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 83).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 78).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 62).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0235() {
    let mut scene = Scene::new("r235", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF5C5849);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 92).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 88).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 73).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0236() {
    let mut scene = Scene::new("r236", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF656254);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 101).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 98).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 84).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0237() {
    let mut scene = Scene::new("r237", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF6E6C5F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 110).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 108).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 95).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0238() {
    let mut scene = Scene::new("r238", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF77766A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 119).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 118).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 106).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0239() {
    let mut scene = Scene::new("r239", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF808075);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 128).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 128).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 117).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0240() {
    let mut scene = Scene::new("r240", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF898A80);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 137).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 138).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 128).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0241() {
    let mut scene = Scene::new("r241", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF92948B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 146).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 148).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 139).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0242() {
    let mut scene = Scene::new("r242", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF9B9E96);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 155).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 158).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 150).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0243() {
    let mut scene = Scene::new("r243", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFA4A8A1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 164).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 168).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 161).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0244() {
    let mut scene = Scene::new("r244", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFADB2AC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 173).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 178).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 172).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0245() {
    let mut scene = Scene::new("r245", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFB6BCB7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 182).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 188).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 183).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0246() {
    let mut scene = Scene::new("r246", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFBFC6C2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 191).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 198).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 194).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0247() {
    let mut scene = Scene::new("r247", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFC8D0CD);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 200).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 208).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 205).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0248() {
    let mut scene = Scene::new("r248", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFD1DAD8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 209).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 218).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 216).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0249() {
    let mut scene = Scene::new("r249", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFDAE4E3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 218).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 228).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 227).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0250() {
    let mut scene = Scene::new("r250", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFE3EEEE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 227).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 238).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 238).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0251() {
    let mut scene = Scene::new("r251", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFECF8F9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 236).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 248).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 249).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0252() {
    let mut scene = Scene::new("r252", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFF60304);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 246).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 3).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 4).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0253() {
    let mut scene = Scene::new("r253", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFFF0D0F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 255).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 13).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 15).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0254() {
    let mut scene = Scene::new("r254", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF08171A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 8).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 23).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 26).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0255() {
    let mut scene = Scene::new("r255", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF112125);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 17).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 33).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 37).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0256() {
    let mut scene = Scene::new("r256", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF1A2B30);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 26).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 43).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 48).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0257() {
    let mut scene = Scene::new("r257", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF23353B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 35).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 53).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 59).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0258() {
    let mut scene = Scene::new("r258", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF2C3F46);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 44).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 63).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 70).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0259() {
    let mut scene = Scene::new("r259", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF354951);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 53).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 73).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 81).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0260() {
    let mut scene = Scene::new("r260", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF3E535C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 62).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 83).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 92).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0261() {
    let mut scene = Scene::new("r261", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF475D67);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 71).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 93).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 103).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0262() {
    let mut scene = Scene::new("r262", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF506772);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 80).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 103).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 114).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0263() {
    let mut scene = Scene::new("r263", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF59717D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 89).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 113).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 125).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0264() {
    let mut scene = Scene::new("r264", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF627B88);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 98).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 123).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 136).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0265() {
    let mut scene = Scene::new("r265", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF6B8593);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 107).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 133).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 147).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0266() {
    let mut scene = Scene::new("r266", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF748F9E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 116).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 143).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 158).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0267() {
    let mut scene = Scene::new("r267", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF7D99A9);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 125).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 153).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 169).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0268() {
    let mut scene = Scene::new("r268", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF86A3B4);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 134).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 163).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 180).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0269() {
    let mut scene = Scene::new("r269", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF8FADBF);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 143).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 173).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 191).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0270() {
    let mut scene = Scene::new("r270", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF98B7CA);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 152).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 183).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 202).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0271() {
    let mut scene = Scene::new("r271", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFA1C1D5);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 161).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 193).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 213).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0272() {
    let mut scene = Scene::new("r272", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFAACBE0);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 170).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 203).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 224).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0273() {
    let mut scene = Scene::new("r273", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFB3D5EB);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 179).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 213).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 235).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0274() {
    let mut scene = Scene::new("r274", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFBCDFF6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 188).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 223).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 246).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0275() {
    let mut scene = Scene::new("r275", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFC5EA01);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 197).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 234).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 1).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0276() {
    let mut scene = Scene::new("r276", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFFCEF40C);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 206).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 244).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 12).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0277() {
    let mut scene = Scene::new("r277", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFFD7FE17);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 215).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 254).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 23).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0278() {
    let mut scene = Scene::new("r278", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFFE10822);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 225).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 8).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 34).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0279() {
    let mut scene = Scene::new("r279", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFFEA122D);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 234).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 18).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 45).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0280() {
    let mut scene = Scene::new("r280", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFFF31C38);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 243).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 28).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 56).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0281() {
    let mut scene = Scene::new("r281", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFFFC2643);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 252).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 38).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 67).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0282() {
    let mut scene = Scene::new("r282", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF05304E);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 5).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 48).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 78).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0283() {
    let mut scene = Scene::new("r283", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF0E3A59);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 14).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 58).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 89).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0284() {
    let mut scene = Scene::new("r284", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF174464);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 23).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 68).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 100).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0285() {
    let mut scene = Scene::new("r285", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF204E6F);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 32).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 78).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 111).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0286() {
    let mut scene = Scene::new("r286", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF29587A);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 41).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 88).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 122).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0287() {
    let mut scene = Scene::new("r287", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF326285);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 50).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 98).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 133).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0288() {
    let mut scene = Scene::new("r288", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF3B6C90);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 59).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 108).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 144).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0289() {
    let mut scene = Scene::new("r289", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF44769B);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 68).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 118).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 155).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0290() {
    let mut scene = Scene::new("r290", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF4D80A6);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 77).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 128).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 166).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0291() {
    let mut scene = Scene::new("r291", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF568AB1);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 86).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 138).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 177).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0292() {
    let mut scene = Scene::new("r292", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF5F94BC);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 95).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 148).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 188).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0293() {
    let mut scene = Scene::new("r293", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF689EC7);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 104).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 158).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 199).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0294() {
    let mut scene = Scene::new("r294", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [8.0, 8.0], [32.0, 32.0, 0.0], 0xFF71A8D2);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 113).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 168).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 210).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0295() {
    let mut scene = Scene::new("r295", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [14.0, 26.0], [32.0, 32.0, 0.0], 0xFF7AB2DD);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 122).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 178).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 221).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0296() {
    let mut scene = Scene::new("r296", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [20.0, 8.0], [32.0, 32.0, 0.0], 0xFF83BCE8);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 131).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 188).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 232).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0297() {
    let mut scene = Scene::new("r297", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [26.0, 26.0], [32.0, 32.0, 0.0], 0xFF8CC6F3);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 140).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 198).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 243).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0298() {
    let mut scene = Scene::new("r298", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [32.0, 8.0], [32.0, 32.0, 0.0], 0xFF95D0FE);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 149).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 208).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 254).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}

#[test]
fn shape_render_case_0299() {
    let mut scene = Scene::new("r299", 64, 64, 30, 1000, 0xff000000);
    scene.add_shape("box", [38.0, 26.0], [32.0, 32.0, 0.0], 0xFF9EDB09);
    let frame = render_scene_skia(&scene, 0, 64, 64).unwrap();
    let center = frame.pixel(32, 32);
    assert!((center[0] as i32 - 158).abs() <= 4, "r {:?}", center);
    assert!((center[1] as i32 - 219).abs() <= 4, "g {:?}", center);
    assert!((center[2] as i32 - 9).abs() <= 4, "b {:?}", center);
    assert_eq!(center[3], 255);
    let corner = frame.pixel(1, 1);
    assert!(
        corner[0] < 16 && corner[1] < 16 && corner[2] < 16,
        "corner {:?}",
        corner
    );
}
