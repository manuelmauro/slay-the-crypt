//! Keyboard and gamepad input: the presses of a frame from both, and which
//! key or button does what.

use bevy::ecs::system::SystemParam;
use bevy::input::ButtonState;
use bevy::input::gamepad::GamepadButtonStateChangedEvent;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use crypt_core::card::CardColor;

/// A button pressed this frame, on the keyboard or a gamepad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    Key(KeyCode),
    Pad(GamepadButton),
}

impl Press {
    pub fn is_pad(self) -> bool {
        matches!(self, Press::Pad(_))
    }
}

/// This frame's presses, in order: keys, then gamepad buttons. Key repeats
/// are never presses (judge-input-at-frame-time).
#[derive(SystemParam)]
pub struct Presses<'w, 's> {
    keys: MessageReader<'w, 's, KeyboardInput>,
    pads: MessageReader<'w, 's, GamepadButtonStateChangedEvent>,
}

impl Presses<'_, '_> {
    pub fn read(&mut self) -> Vec<Press> {
        let keys = self
            .keys
            .read()
            .filter(|m| !m.repeat && m.state == ButtonState::Pressed)
            .map(|m| Press::Key(m.key_code));
        let pads = self
            .pads
            .read()
            .filter(|m| m.state == ButtonState::Pressed)
            .map(|m| Press::Pad(m.button));
        keys.chain(pads).collect()
    }
}

/// The menus' keys, each also answered by the gamepad buttons that stand
/// for it.
#[derive(SystemParam)]
pub struct Buttons<'w, 's> {
    keys: Res<'w, ButtonInput<KeyCode>>,
    pads: Query<'w, 's, &'static Gamepad>,
}

impl Buttons<'_, '_> {
    pub fn just_pressed(&self, key: KeyCode) -> bool {
        self.just_pressed_or(key, menu_buttons(key))
    }

    /// `key`, or one of `buttons` instead of its usual stand-ins.
    pub fn just_pressed_or(&self, key: KeyCode, buttons: &[GamepadButton]) -> bool {
        self.keys.just_pressed(key)
            || buttons
                .iter()
                .any(|&b| self.pads.iter().any(|pad| pad.just_pressed(b)))
    }
}

/// The gamepad buttons that stand for `key` on the menus, the guide and
/// calibration.
pub fn menu_buttons(key: KeyCode) -> &'static [GamepadButton] {
    use GamepadButton::*;
    match key {
        KeyCode::ArrowUp => &[DPadUp],
        KeyCode::ArrowDown => &[DPadDown],
        KeyCode::ArrowLeft => &[DPadLeft],
        KeyCode::ArrowRight => &[DPadRight],
        KeyCode::Enter => &[South, Start],
        KeyCode::Space => &[South],
        KeyCode::Escape => &[East],
        KeyCode::KeyR => &[West],
        _ => &[],
    }
}

/// The key that hits a colour's notes: attacks on the right hand, skills on
/// the left, starter cards on the index fingers.
pub const fn color_key(color: CardColor) -> KeyCode {
    match color {
        CardColor::Red => KeyCode::KeyJ,
        CardColor::Blue => KeyCode::KeyF,
        CardColor::Yellow => KeyCode::KeyK,
        CardColor::Green => KeyCode::KeyD,
    }
}

/// The gamepad face button that hits a colour's notes: the one of that
/// colour on an Xbox pad.
pub const fn color_button(color: CardColor) -> GamepadButton {
    match color {
        CardColor::Red => GamepadButton::East,
        CardColor::Blue => GamepadButton::West,
        CardColor::Yellow => GamepadButton::North,
        CardColor::Green => GamepadButton::South,
    }
}

/// What a colour's key or button is called on screen.
pub const fn color_label(color: CardColor, pad: bool) -> &'static str {
    match (color, pad) {
        (CardColor::Red, false) => "J",
        (CardColor::Blue, false) => "F",
        (CardColor::Yellow, false) => "K",
        (CardColor::Green, false) => "D",
        (CardColor::Red, true) => "B",
        (CardColor::Blue, true) => "X",
        (CardColor::Yellow, true) => "Y",
        (CardColor::Green, true) => "A",
    }
}

pub const PARRY_KEY: KeyCode = KeyCode::Space;

/// Any shoulder button parries.
pub const PARRY_BUTTONS: [GamepadButton; 4] = [
    GamepadButton::LeftTrigger,
    GamepadButton::RightTrigger,
    GamepadButton::LeftTrigger2,
    GamepadButton::RightTrigger2,
];

/// What the parry key or button is called on a staff cell: two letters, to
/// clear the slot's count.
pub const fn parry_label(pad: bool) -> &'static str {
    if pad { "RB" } else { "Sp" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::input::keyboard::Key;

    /// Wrong-answer: a menu key with no stand-in, or with another key's.
    /// Ruled-out-by: the whole table, both ways round for Enter and Space.
    #[test]
    fn the_menus_buttons_stand_for_their_keys() {
        use GamepadButton::*;
        let table = [
            (KeyCode::ArrowUp, &[DPadUp][..]),
            (KeyCode::ArrowDown, &[DPadDown]),
            (KeyCode::ArrowLeft, &[DPadLeft]),
            (KeyCode::ArrowRight, &[DPadRight]),
            (KeyCode::Enter, &[South, Start]),
            (KeyCode::Space, &[South]),
            (KeyCode::Escape, &[East]),
            (KeyCode::KeyR, &[West]),
            (KeyCode::KeyJ, &[]),
        ];
        for (key, buttons) in table {
            assert_eq!(menu_buttons(key), buttons, "{key:?}");
        }
        assert!(Press::Pad(South).is_pad());
        assert!(!Press::Key(KeyCode::KeyJ).is_pad());
    }

    fn buttons_pressed(key: Option<KeyCode>, button: Option<GamepadButton>) -> [bool; 4] {
        let mut world = World::new();
        let mut keys = ButtonInput::<KeyCode>::default();
        if let Some(k) = key {
            keys.press(k);
        }
        world.insert_resource(keys);
        let mut pad = Gamepad::default();
        if let Some(b) = button {
            pad.digital_mut().press(b);
        }
        world.spawn(pad);
        world
            .run_system_once(|b: Buttons| {
                [
                    b.just_pressed(KeyCode::Enter),
                    b.just_pressed(KeyCode::Escape),
                    b.just_pressed_or(KeyCode::Enter, &[GamepadButton::Start]),
                    b.just_pressed(KeyCode::Space),
                ]
            })
            .unwrap()
    }

    /// Wrong-answer: buttons that ignore the gamepad, or that answer every
    /// key. Ruled-out-by: A answers Enter and Space only; Start answers the
    /// explicit list; the keyboard alone still works.
    #[test]
    fn a_menu_key_is_pressed_by_the_key_or_its_button() {
        assert_eq!(
            buttons_pressed(None, Some(GamepadButton::South)),
            [true, false, false, true]
        );
        assert_eq!(
            buttons_pressed(None, Some(GamepadButton::Start)),
            [true, false, true, false]
        );
        assert_eq!(
            buttons_pressed(Some(KeyCode::Escape), None),
            [false, true, false, false]
        );
        assert_eq!(buttons_pressed(None, None), [false; 4]);
    }

    /// Wrong-answer: key repeats or releases taken as presses.
    /// Ruled-out-by: a repeat, a release and a pad release are all dropped.
    #[test]
    fn presses_are_new_key_and_button_downs_in_order() {
        let mut world = World::new();
        world.init_resource::<Messages<KeyboardInput>>();
        world.init_resource::<Messages<GamepadButtonStateChangedEvent>>();
        let key = |key_code, state, repeat| KeyboardInput {
            key_code,
            logical_key: Key::Space,
            state,
            text: None,
            repeat,
            window: Entity::PLACEHOLDER,
        };
        world.write_message(key(KeyCode::KeyJ, ButtonState::Pressed, false));
        world.write_message(key(KeyCode::KeyK, ButtonState::Pressed, true));
        world.write_message(key(KeyCode::KeyF, ButtonState::Released, false));
        for (button, state) in [
            (GamepadButton::East, ButtonState::Released),
            (GamepadButton::West, ButtonState::Pressed),
        ] {
            world.write_message(GamepadButtonStateChangedEvent::new(
                Entity::PLACEHOLDER,
                button,
                state,
            ));
        }
        let presses = world.run_system_once(|mut p: Presses| p.read()).unwrap();
        assert_eq!(
            presses,
            [Press::Key(KeyCode::KeyJ), Press::Pad(GamepadButton::West)]
        );
    }

    #[test]
    fn every_colour_has_its_own_key_and_button() {
        let keys: Vec<_> = CardColor::ALL.map(color_key).into();
        let buttons: Vec<_> = CardColor::ALL.map(color_button).into();
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(keys[i], keys[j]);
                assert_ne!(buttons[i], buttons[j]);
            }
            assert_ne!(keys[i], PARRY_KEY);
            assert!(!PARRY_BUTTONS.contains(&buttons[i]));
        }
    }
}
