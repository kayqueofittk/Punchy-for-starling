use mod_api::{self, ClientHost, Flow, Hand, Hooks, MovementInputUpdateEvent, RenderHandEvent};
use std::sync::Mutex;

#[derive(Default, Clone, Copy)]
struct Motion {
    moving: bool,
    sprinting: bool,
    phase: f32,
    last_tick: f32,
}

#[derive(Default)]
struct Mod {
    motion: Mutex<Motion>,
}

fn phase_delta(tick: f32, last_tick: f32, moving: bool, sprinting: bool) -> f32 {
    if !moving {
        return 0.0;
    }
    let speed = if sprinting { 2.4 } else { 1.2 };
    (tick - last_tick).max(0.0) * speed
}

fn walk_pose(moving: bool, sprinting: bool, phase: f32, swing: f32) -> ([f32; 3], [f32; 3]) {
    let bob = if moving {
        phase.sin() * if sprinting { 0.035 } else { 0.018 }
    } else {
        0.0
    };
    let sway = if moving {
        phase.cos() * if sprinting { 0.025 } else { 0.012 }
    } else {
        0.0
    };
    let attack = if swing > 0.0 { (swing * 2.0).min(1.0) } else { 0.0 };
    let translation = [sway, bob - attack * 0.06, attack * 0.12];
    let rotation = [
        attack * 18.0,
        sway * 120.0,
        -attack * 10.0 + sway * 80.0,
    ];
    (translation, rotation)
}

#[mod_api::sunrise_mod]
impl Hooks for Mod {
    fn movement_input_update(
        &self,
        _host: &dyn ClientHost,
        event: &mut MovementInputUpdateEvent<'_>,
    ) {
        let [left, forward] = event.input.move_vector;
        let magnitude = (left * left + forward * forward).sqrt();
        let mut motion = self.motion.lock().unwrap();
        motion.moving = magnitude > 0.01;
        motion.sprinting = event.input.key_presses.sprint && motion.moving;
    }

    fn render_hand(
        &self,
        host: &dyn ClientHost,
        event: &mut RenderHandEvent<'_, '_>,
    ) -> Flow {
        if event.render.hand != Hand::Main {
            return Flow::Continue;
        }

        let tick = host.gui_ticks() as f32;
        let mut motion = self.motion.lock().unwrap();
        motion.phase =
            (motion.phase + phase_delta(tick, motion.last_tick, motion.moving, motion.sprinting))
                .rem_euclid(std::f32::consts::TAU);
        motion.last_tick = tick;

        let (translation, rotation) = walk_pose(
            motion.moving,
            motion.sprinting,
            motion.phase,
            event.render.swing,
        );

        event.render.translation[0] += translation[0];
        event.render.translation[1] += translation[1];
        event.render.translation[2] += translation[2];
        event.render.rotation[0] += rotation[0];
        event.render.rotation[1] += rotation[1];
        event.render.rotation[2] += rotation[2];

        Flow::Continue
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_has_no_walk_offset() {
        let (translation, rotation) = walk_pose(false, false, 1.0, 0.0);
        assert_eq!(translation, [0.0, 0.0, 0.0]);
        assert_eq!(rotation, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn walking_and_sprinting_move_the_hand() {
        let (walk, _) = walk_pose(true, false, std::f32::consts::FRAC_PI_2, 0.0);
        let (sprint, _) = walk_pose(true, true, std::f32::consts::FRAC_PI_2, 0.0);
        assert!(walk[1].abs() > 0.0);
        assert!(sprint[1].abs() > walk[1].abs());
    }

    #[test]
    fn attack_adds_weight() {
        let (translation, rotation) = walk_pose(false, false, 0.0, 0.5);
        assert!(translation[2] > 0.0);
        assert!(translation[1] < 0.0);
        assert!(rotation[0] > 0.0);
    }
}
