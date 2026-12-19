// rattle-tr: glam'in kendi testleri `tests/` altındaydı (Rattle'a taşınan kopyada yok); kütüphane içinde
// tek test vardı (`align16`, ham işaretçili, Rattle derlemesinde kapalı). Bunlar Rattle'da da çalışan,
// ham işaretçisiz birkaç temel hesap.

use crate::{Affine3, Mat3, Quat, Vec2, Vec3, Vec4};

#[test]
fn vektorler() {
    let a = Vec3::new(1.0, 2.0, 3.0);
    let b = Vec3::new(4.0, 5.0, 6.0);
    assert_eq!(a + b, Vec3::new(5.0, 7.0, 9.0));
    assert_eq!(a.dot(b), 32.0);
    assert_eq!(Vec3::X.cross(Vec3::Y), Vec3::Z);
    assert_eq!(Vec2::new(3.0, 4.0).length(), 5.0);
    assert_eq!(Vec4::new(1.0, 2.0, 3.0, 4.0).to_array(), [1.0, 2.0, 3.0, 4.0]);
}

#[test]
fn matris_ve_donusum() {
    let m = Mat3::from_cols(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 4.0, 0.0), Vec3::new(0.0, 0.0, 8.0));
    assert_eq!(m * Vec3::ONE, Vec3::new(2.0, 4.0, 8.0));
    assert_eq!(m.inverse() * Vec3::new(2.0, 4.0, 8.0), Vec3::ONE);
    let t = Affine3::from_translation(Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(t.transform_point3(Vec3::ZERO), Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(t.translation, Vec3::new(1.0, 2.0, 3.0));
}

#[test]
fn dordey() {
    let q = Quat::from_rotation_z(core::f32::consts::FRAC_PI_2);
    let v = q * Vec3::X;
    assert!((v - Vec3::Y).length() < 1e-6);
}
