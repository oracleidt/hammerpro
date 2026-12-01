use hp_render::{LightKind, PreviewLight};

pub const SUNRISE: f64 = 6.0;
pub const SUNSET: f64 = 18.0;
const MAX_ELEVATION_DEG: f64 = 70.0;
const DAWN_COLOR: [f32; 3] = [1.0, 0.55, 0.3];
const NIGHT_AMBIENT: [f32; 3] = [0.035, 0.045, 0.08];
const DEFAULT_YAW_DEG: f64 = 45.0;

pub fn sun_height(hours: f64) -> f64 {
    let t = (hours - SUNRISE) / (SUNSET - SUNRISE);
    (t * std::f64::consts::PI).sin()
}

pub fn sun_direction(hours: f64, base_yaw_deg: f64) -> [f32; 3] {
    let height = sun_height(hours);
    let elevation = (height.max(-1.0) * MAX_ELEVATION_DEG).to_radians();
    let yaw = (base_yaw_deg + (hours - 12.0) * 15.0).to_radians();
    let dir = [elevation.cos() * yaw.cos(), elevation.cos() * yaw.sin(), -elevation.sin()];
    dir.map(|c| c as f32)
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

pub fn apply(
    minutes: u16,
    sun: Option<PreviewLight>,
    ambient: Option<[f32; 3]>,
) -> (Option<PreviewLight>, Option<[f32; 3]>) {
    let hours = f64::from(minutes.min(1439)) / 60.0;
    let height = sun_height(hours);
    let day = height.clamp(0.0, 1.0) as f32;
    let warm = (height * 3.0).clamp(0.0, 1.0) as f32;
    let sun = sun.map(|mut l| {
        let base_yaw = match l.kind {
            LightKind::Directional { dir } if dir[0].abs() + dir[1].abs() > 1e-4 => {
                f64::from(dir[1]).atan2(f64::from(dir[0])).to_degrees()
            }
            _ => DEFAULT_YAW_DEG,
        };
        l.kind = LightKind::Directional { dir: sun_direction(hours, base_yaw) };
        l.color = lerp3(DAWN_COLOR, l.color, warm);
        l.intensity *= (day * 1.6).min(1.0);
        l
    });
    let ambient = ambient.map(|a| lerp3(NIGHT_AMBIENT, a, (day * 1.4 + 0.05).min(1.0)));
    (sun, ambient)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sun() -> PreviewLight {
        PreviewLight {
            kind: LightKind::Directional { dir: [0.5, 0.5, -0.7] },
            pos: [0.0; 3],
            color: [1.0, 1.0, 0.9],
            intensity: 2.0,
            range: 0.0,
            falloff: None,
        }
    }

    #[test]
    fn noon_is_bright_and_high_night_is_dark_and_dawn_is_warm() {
        let (noon, a_noon) = apply(12 * 60, Some(sun()), Some([0.3; 3]));
        let noon = noon.unwrap();
        assert!((noon.intensity - 2.0).abs() < 1e-6);
        let LightKind::Directional { dir } = noon.kind else { panic!() };
        assert!(dir[2] < -0.9, "high sun points down: {dir:?}");
        assert!((a_noon.unwrap()[0] - 0.3).abs() < 1e-6);
        let (night, a_night) = apply(0, Some(sun()), Some([0.3; 3]));
        assert_eq!(night.unwrap().intensity, 0.0);
        assert!(a_night.unwrap()[0] < 0.1);
        let (dawn, _) = apply(6 * 60 + 30, Some(sun()), Some([0.3; 3]));
        let dawn = dawn.unwrap();
        assert!(dawn.color[2] < 0.6 && dawn.intensity > 0.0, "{dawn:?}");
        let (none, _) = apply(720, None, None);
        assert!(none.is_none());
    }

    #[test]
    fn the_sun_turns_through_the_day() {
        let morning = sun_direction(9.0, 0.0);
        let evening = sun_direction(15.0, 0.0);
        assert!((morning[1] + evening[1]).abs() < 1e-5 && morning[1] < 0.0);
        assert!((sun_height(12.0) - 1.0).abs() < 1e-9 && sun_height(0.0) < 0.0);
    }
}
