//! CayMac's four animations in Horizon's BODY_PARTS order. Each model
//! carries only its own action. Vanilla supplies the initial rotations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub eating: bool,
    pub maps: bool,
    pub climbing: bool,
    pub boats: bool,
}

impl Settings {
    pub fn from_bits(bits: u8) -> Self {
        let on = |mask: u8| bits & 1 != 0 && bits & mask != 0;
        Self { eating: on(2), maps: on(4), climbing: on(8), boats: on(16) }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Eat { left: bool, ticks: f32 },
    Map { right: bool, left: bool },
    Climb { height: f32, moving: bool },
    Row { right: f32, left: f32 },
}

pub fn map_pose(main: Option<&str>, off: Option<&str>, left_handed: bool) -> Option<Action> {
    let map = |id| matches!(id, Some("minecraft:map" | "minecraft:filled_map"));
    let (main_map, off_map) = (map(main), map(off));
    if !main_map && !off_map {
        return None;
    }
    let both = main.is_none() || off.is_none() || main_map && off_map;
    Some(Action::Map {
        right: both || if left_handed { off_map } else { main_map },
        left: both || if left_handed { main_map } else { off_map },
    })
}

impl Action {
    pub fn apply(self, age: f32, poses: &mut [[f32; 9]; 6]) {
        let [head, _, right_arm, left_arm, right_leg, left_leg] = poses;
        let (pitch, yaw) = (head[3], head[4]);
        match self {
            Self::Eat { left, ticks } => {
                let t = (ticks / 4.0).clamp(0.0, 1.0);
                let ease = t * t * (3.0 - 2.0 * t);
                let chew = (ticks * 1.2).sin();
                let side = if left { 1.0 } else { -1.0 };
                let arm = if left { left_arm } else { right_arm };
                let target = [
                    -1.65 + pitch * 0.6 + chew * 0.12 * ease,
                    side * (0.52 - chew * 0.06 * ease) + yaw * 0.35,
                    -side * 0.28,
                ];
                for (value, goal) in arm[3..6].iter_mut().zip(target) {
                    *value += (goal - *value) * ease;
                }
                head[3] += chew.max(0.0) * 0.08 * ease;
            }
            Self::Map { right, left } => {
                let lift = -1.25 + pitch * 0.4 + (age * 0.08).sin() * 0.025;
                if right {
                    right_arm[3..6].copy_from_slice(&[lift, -0.45 + yaw * 0.35, 0.25]);
                }
                if left {
                    left_arm[3..6].copy_from_slice(&[lift, 0.45 + yaw * 0.35, -0.25]);
                }
            }
            Self::Climb { height, moving } => {
                let cycle = if moving { (height * 5.0 + age * 0.15).sin() } else { 0.5 };
                right_arm[3..6].copy_from_slice(&[-2.45 + cycle * 0.65, 0.18, 0.12]);
                left_arm[3..6].copy_from_slice(&[-2.45 - cycle * 0.65, -0.18, -0.12]);
                right_leg[3] = if moving { cycle * 0.55 } else { 0.0 };
                left_leg[3] = -right_leg[3];
            }
            Self::Row { right, left } => {
                for (arm, phase, side) in [(right_arm, right, 1.0), (left_arm, left, -1.0)] {
                    arm[3..6].copy_from_slice(&[
                        -0.78 + phase.cos() * 0.32,
                        side * (0.38 + phase.sin() * 0.18),
                        side * 0.12,
                    ]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_master_suppresses_every_action_without_changing_their_settings() {
        let disabled = Settings::from_bits(0b11110);
        assert!(!disabled.eating && !disabled.maps && !disabled.climbing && !disabled.boats);
        let maps = Settings::from_bits(0b00101);
        assert!(maps.maps && !maps.eating && !maps.climbing && !maps.boats);
    }

    #[test]
    fn eating_lifts_only_the_used_arm_and_preserves_pose_translation_and_scale() {
        let mut poses = [[0.; 9]; 6];
        poses[3] = [5., 2., 0., -0.3, 0., 0., 1., 1., 1.];
        let before = poses;
        Action::Eat { left: true, ticks: 0. }.apply(0., &mut poses);
        assert_eq!(poses, before);
        Action::Eat { left: true, ticks: 6. }.apply(0., &mut poses);
        assert!(poses[3][3] < -1.5 && poses[3][4] > 0.4 && poses[0][3] > 0.);
        assert_eq!(poses[2], before[2]);
        assert_eq!(&poses[3][..3], &before[3][..3]);
        assert_eq!(&poses[3][6..], &before[3][6..]);
    }

    #[test]
    fn maps_use_the_free_hand_but_leave_other_items_alone() {
        let map = Some("minecraft:filled_map");
        let shield = Some("minecraft:shield");
        let mut poses = [[0.; 9]; 6];
        map_pose(map, None, false).unwrap().apply(0., &mut poses);
        assert_eq!(&poses[2][3..6], &[-1.25, -0.45, 0.25]);
        assert_eq!(&poses[3][3..6], &[-1.25, 0.45, -0.25]);
        let mut left = [[0.; 9]; 6];
        map_pose(map, shield, true).unwrap().apply(0., &mut left);
        assert_eq!(left[2], [0.; 9]);
        assert_eq!(left[3], poses[3]);
        assert_eq!(map_pose(Some("example:maple"), None, false), None);
    }

    #[test]
    fn climbing_steps_alternate_and_stop_at_rest() {
        let mut poses = [[0.; 9]; 6];
        Action::Climb { height: 0.3, moving: true }.apply(0., &mut poses);
        assert!(poses[4][3] > 0.54 && poses[5][3] < -0.54);
        assert!(poses[2][3] > poses[3][3]);
        Action::Climb { height: 0.3, moving: false }.apply(1., &mut poses);
        assert_eq!([poses[4][3], poses[5][3]], [0., 0.]);
    }

    #[test]
    fn rowing_follows_each_paddle_independently() {
        let mut poses = [[0.; 9]; 6];
        Action::Row { right: 0., left: std::f32::consts::PI }.apply(0., &mut poses);
        assert!((poses[2][3] + 0.46).abs() < 1e-5);
        assert!((poses[3][3] + 1.10).abs() < 1e-5);
        assert_eq!(&poses[4..], &[[0.; 9]; 2]);
    }
}
