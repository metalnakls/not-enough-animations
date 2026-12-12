//! Horizon's player overlay runs after vanilla animation and before equipment
//! and 3D skin layers are drawn. A foreign overlay (e.g. an emote) wins.
use super::Game;
use horizon_client::mobs::{Mob, anim::{self, BodyPose}};
use horizon_core::use_animation::UseAnimation;
use not_enough_animations::runtime::{Action, Settings, map_pose};
use std::any::Any;
use std::sync::Arc;

#[derive(Debug)]
struct Overlay(Action);

impl BodyPose for Overlay {
    fn pose(&self, age: f32, _: &[[f32; 9]; 6], poses: &mut [[f32; 9]; 6]) -> bool {
        self.0.apply(age, poses);
        true
    }
}

// Avoid marking a remote model changed unless its own overlay needs an update.
fn changed(model: &Mob, action: Option<Action>) -> bool {
    match model.emote.as_deref() {
        None => action.is_some(),
        Some(current) => {
            let any: &dyn Any = current;
            any.downcast_ref::<Overlay>().is_some_and(|o| Some(o.0) != action)
        }
    }
}

fn install(model: &mut Mob, action: Option<Action>) {
    if let Some(action) = action
        && let Some(unique) = model.emote.as_mut().and_then(Arc::get_mut)
    {
        let any: &mut dyn Any = unique;
        if let Some(overlay) = any.downcast_mut::<Overlay>() {
            overlay.0 = action;
            return;
        }
    }
    model.emote = action.map(|a| Arc::new(Overlay(a)) as Arc<dyn BodyPose>);
}

fn hand_pose(m: &Mob, settings: Settings, partial: f32) -> Option<Action> {
    let extra = &m.extra;
    if extra.using_item > 0 {
        return (settings.eating && matches!(extra.use_animation, UseAnimation::Eat | UseAnimation::Drink))
            .then_some(Action::Eat {
                left: m.main_arm_left() != extra.using_off_hand,
                ticks: extra.using_item as f32 + partial,
            });
    }
    if settings.maps {
        let map = map_pose(extra.main_hand_id(), extra.off_hand_id(), m.main_arm_left())?;
        return (anim::state(m, partial).swing <= 0.0).then_some(map);
    }
    None
}

fn select(game: &Game<'_>, m: &Mob, own: bool, settings: Settings, partial: f32) -> Option<Action> {
    if m.removed || !m.alive() || m.extra.spectator {
        return None;
    }
    if let Some(action) = hand_pose(m, settings, partial) {
        return Some(action);
    }
    let mount = if own { game.riding } else { m.extra.mount };
    if let Some(vehicle) = mount {
        if !settings.boats {
            return None;
        }
        let boat = game.boats.iter().find(|boat| boat.id == vehicle)?;
        let rider = if own { game.own_entity_id() as u32 } else { m.id };
        if boat.listed_passengers.first().is_some_and(|&driver| driver != rider) {
            return None;
        }
        return Some(Action::Row {
            right: boat.rowing_time(1, partial),
            left: boat.rowing_time(0, partial),
        });
    }
    if !settings.climbing {
        return None;
    }
    let climbing = if own {
        game.player.as_ref().is_some_and(|p| !p.ground.on_ground) && game.player_on_climbable()
    } else {
        !m.on_ground && (m.climbing || game.native_mob_is_climbing(m))
    };
    climbing.then_some(Action::Climb {
        height: m.position.y as f32,
        moving: m.limb_speed > 0.01 || m.velocity.y.abs() > 0.01,
    })
}

pub fn frame(game: &mut Game<'_>, partial: f32) {
    let settings = not_enough_animations::settings();
    if let Some(m) = game.player_model.as_ref() {
        let action = select(game, m, true, settings, partial);
        if changed(m, action) && let Some(m) = game.player_model.as_mut() {
            install(m, action);
        }
    }
    for i in 0..game.mobs.len() {
        let m = &game.mobs[i];
        if &*m.kind.id == "minecraft:player" {
            let action = select(game, m, false, settings, partial);
            if changed(m, action) {
                install(&mut game.mobs[i], action);
            }
        }
    }
}
