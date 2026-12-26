//! Pointer details egui does not keep: every position between two frames, pen pressure,
//! which device scrolls, and gestures made with several fingers.

use egui::{Event, PointerButton, Pos2, TouchPhase, Vec2};

use crate::config::ScrollAction;

/// What the mouse, pen or finger did since the last frame.
#[derive(Debug, Default)]
pub struct PointerInput {
    /// The first press of the left or right button, where it happened.
    pub press: Option<(Pos2, PointerButton)>,
    /// Pressure at that press.
    pub press_force: Option<f32>,
    /// Positions after the press (or since the last frame), up to the release.
    pub moves: Vec<(Pos2, Option<f32>)>,
    /// Left and right button.
    pub released: [bool; 2],
    /// A pen that reports pressure was used since the start.
    pub pen_seen: bool,
    /// Something is touching the screen.
    touching: bool,
    /// The current contact is a pen.
    pen: bool,
    force: Option<f32>,
    /// The contact has not been lifted yet.
    contact_open: bool,
}

/// Windows reports this pressure for every finger, so it says nothing.
const FINGER_FORCE: f32 = 0.5;

impl PointerInput {
    pub fn update(&mut self, input: &egui::InputState) {
        self.read(&input.events);
    }

    /// Whether a finger (not a pen or the mouse) is or just was on the screen.
    pub fn is_finger(&self) -> bool {
        self.touching && !self.pen
    }

    fn read(&mut self, events: &[Event]) {
        self.press = None;
        self.press_force = None;
        self.moves.clear();
        self.released = [false; 2];
        if !self.contact_open {
            // The last contact ended in an earlier frame.
            self.touching = false;
            self.pen = false;
        }
        for event in events {
            match event {
                Event::Touch { phase, force, .. } => match phase {
                    TouchPhase::Start | TouchPhase::Move => {
                        if *phase == TouchPhase::Start && !self.contact_open {
                            self.pen = false;
                        }
                        self.contact_open = true;
                        self.touching = true;
                        let force = force.filter(|f| f.is_finite());
                        if force.is_some_and(|f| (f - FINGER_FORCE).abs() > 1e-3) {
                            self.pen = true;
                            self.pen_seen = true;
                        }
                        self.force = force.filter(|_| self.pen);
                    }
                    TouchPhase::End | TouchPhase::Cancel => {
                        self.contact_open = false;
                        self.force = None;
                    }
                },
                Event::PointerMoved(pos) if self.released == [false; 2] => {
                    self.moves.push((*pos, self.force));
                }
                Event::PointerButton {
                    pos,
                    button: button @ (PointerButton::Primary | PointerButton::Secondary),
                    pressed,
                    ..
                } => {
                    if *pressed {
                        if self.press.is_none() {
                            self.press = Some((*pos, *button));
                            self.press_force = self.force;
                            self.moves.clear();
                        }
                    } else {
                        self.released[usize::from(*button == PointerButton::Secondary)] = true;
                    }
                }
                _ => {}
            }
        }
    }
}

/// Remembers which device scrolled last.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct WheelState {
    /// Until this time (egui time), scrolling is taken to come from a touchpad.
    touchpad_until: f64,
}

/// Scrolling this frame, split by what it should do.
#[derive(Debug, Default, PartialEq)]
pub struct WheelInput {
    /// Zoom, in mouse wheel notches; positive = away from the user.
    pub lines: f32,
    /// How far to move the view, in points.
    pub pan: Vec2,
}

/// How far one wheel notch moves the view, in points.
const POINTS_PER_LINE: f32 = 80.0;
/// Pauses in a touchpad swipe shorter than this don't end it.
const TOUCHPAD_SECONDS: f64 = 0.4;

/// Sorts this frame's scroll events. Windows reports touchpads as wheels that turn by
/// odd fractions of a notch or sideways, while a mouse turns by whole notches (or, on
/// high-resolution wheels, by eighths). Ctrl+scroll is left out: egui turns it into zoom,
/// and pinching a touchpad arrives that way.
pub fn wheel_input(
    events: &[Event],
    action: ScrollAction,
    state: WheelState,
    now: f64,
) -> (WheelInput, WheelState) {
    let mut out = WheelInput::default();
    let mut state = state;
    for event in events {
        let Event::MouseWheel {
            unit,
            delta,
            modifiers,
        } = event
        else {
            continue;
        };
        if modifiers.ctrl || modifiers.command {
            continue;
        }
        let points = *unit == egui::MouseWheelUnit::Point;
        let odd = |v: f32| (v * 8.0 - (v * 8.0).round()).abs() > 1e-3;
        let sideways = delta.x != 0.0 && !modifiers.shift;
        if points || sideways || odd(delta.x) || odd(delta.y) {
            state.touchpad_until = now + TOUCHPAD_SECONDS;
        }
        let touchpad = now < state.touchpad_until;
        let moves = match action {
            ScrollAction::Auto => touchpad,
            ScrollAction::Zoom => false,
            ScrollAction::Move => true,
        };
        if moves {
            let mut by = if points {
                *delta
            } else {
                *delta * POINTS_PER_LINE
            };
            if modifiers.shift && !touchpad && by.x == 0.0 {
                by = Vec2::new(by.y, 0.0);
            }
            out.pan += by;
        } else {
            // Shift+wheel scrolls sideways on many mice; zoom either way.
            let turned = if delta.y != 0.0 { delta.y } else { delta.x };
            out.lines += if points {
                turned / POINTS_PER_LINE
            } else {
                turned
            };
        }
    }
    (out, state)
}

/// Two or more fingers on the screen, from the second one landing to the last lifted.
#[derive(Debug, Clone, Copy)]
pub struct TouchGesture {
    started: f64,
    fingers: usize,
    moved: Vec2,
    zoom: f32,
    /// It moved or zoomed too far for a tap.
    dragged: bool,
}

impl TouchGesture {
    /// Longest tap in seconds and how far the fingers may slide during it, in points.
    const TAP_SECONDS: f64 = 0.35;
    const TAP_SLIDE: f32 = 12.0;

    pub fn new(now: f64) -> Self {
        Self {
            started: now,
            fingers: 0,
            moved: Vec2::ZERO,
            zoom: 1.0,
            dragged: false,
        }
    }

    pub fn follow(&mut self, fingers: usize, moved: Vec2, zoom: f32) {
        self.fingers = self.fingers.max(fingers);
        self.moved += moved;
        self.zoom *= zoom;
        self.dragged |= self.moved.length() > Self::TAP_SLIDE || !(0.9..=1.1).contains(&self.zoom);
    }

    /// The most fingers that were down together.
    pub fn fingers(&self) -> usize {
        self.fingers
    }

    /// Whether lifting the fingers now is a tap.
    pub fn may_be_tap(&self, now: f64) -> bool {
        !self.dragged && now - self.started <= Self::TAP_SECONDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Modifiers, MouseWheelUnit, TouchDeviceId, TouchId};

    fn wheel(unit: MouseWheelUnit, x: f32, y: f32, modifiers: Modifiers) -> Event {
        Event::MouseWheel {
            unit,
            delta: Vec2::new(x, y),
            modifiers,
        }
    }

    fn touch(phase: TouchPhase, force: Option<f32>) -> Event {
        Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos: Pos2::ZERO,
            force,
        }
    }

    fn button(x: f32, pressed: bool) -> Event {
        Event::PointerButton {
            pos: Pos2::new(x, 0.0),
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn a_mouse_wheel_zooms_and_a_touchpad_moves_the_view() {
        use MouseWheelUnit::{Line, Point};
        let none = Modifiers::NONE;
        let auto =
            |events: &[Event], state, now| wheel_input(events, ScrollAction::Auto, state, now);
        let start = WheelState::default();
        // Whole notches and the eighths of high-resolution wheels: a mouse.
        let (mouse, state) = auto(
            &[wheel(Line, 0.0, 1.0, none), wheel(Line, 0.0, 0.125, none)],
            start,
            10.0,
        );
        assert_eq!((mouse.lines, mouse.pan), (1.125, Vec2::ZERO));
        // Odd fractions: a touchpad, and it stays one until the fingers rest.
        let (pad, state) = auto(&[wheel(Line, 0.0, 0.34, none)], state, 11.0);
        assert_eq!(pad.lines, 0.0);
        assert!((pad.pan.y - 27.2).abs() < 0.01);
        let (pad, state) = auto(&[wheel(Line, 0.0, 1.0, none)], state, 11.2);
        assert_eq!((pad.lines, pad.pan.y), (0.0, 80.0));
        let (mouse, _) = auto(&[wheel(Line, 0.0, 1.0, none)], state, 12.0);
        assert_eq!(mouse.lines, 1.0);
        // Sideways and exact points.
        let (pad, _) = auto(&[wheel(Line, -1.0, 0.0, none)], start, 0.0);
        assert_eq!(pad.pan, Vec2::new(-80.0, 0.0));
        let (pad, _) = auto(&[wheel(Point, 12.0, -30.0, none)], start, 0.0);
        assert_eq!(pad.pan, Vec2::new(12.0, -30.0));
        // Ctrl+scroll is pinch, handled through egui's zoom factor.
        let ctrl = [wheel(Line, 0.0, 3.0, Modifiers::CTRL)];
        assert_eq!(auto(&ctrl, start, 0.0).0, WheelInput::default());
        // The settings override the guess.
        let both = [wheel(Line, 0.0, 0.34, none), wheel(Point, 0.0, 40.0, none)];
        let (zoom, _) = wheel_input(&both, ScrollAction::Zoom, start, 0.0);
        assert!((zoom.lines - 0.84).abs() < 1e-4 && zoom.pan == Vec2::ZERO);
        let one = [wheel(Line, 0.0, 1.0, none)];
        let (moved, _) = wheel_input(&one, ScrollAction::Move, start, 0.0);
        assert_eq!((moved.lines, moved.pan.y), (0.0, 80.0));
    }

    #[test]
    fn every_position_of_a_fast_stroke_is_kept() {
        let mut p = PointerInput::default();
        let at = |x: f32| Event::PointerMoved(Pos2::new(x, 0.0));
        p.read(&[
            at(1.0),
            button(2.0, true),
            at(3.0),
            at(9.0),
            button(9.0, false),
            at(20.0),
        ]);
        assert_eq!(p.press, Some((Pos2::new(2.0, 0.0), PointerButton::Primary)));
        let xs: Vec<f32> = p.moves.iter().map(|m| m.0.x).collect();
        assert_eq!(xs, [3.0, 9.0], "from the press to the release");
        assert_eq!(p.released, [true, false]);
        p.read(&[]);
        assert!(p.press.is_none() && p.moves.is_empty() && p.released == [false; 2]);
    }

    #[test]
    fn a_pen_is_told_from_a_finger_and_the_mouse() {
        let mut p = PointerInput::default();
        p.read(&[touch(TouchPhase::Start, Some(0.5)), button(0.0, true)]);
        assert!(p.is_finger() && !p.pen_seen && p.press_force.is_none());
        p.read(&[touch(TouchPhase::End, None), button(0.0, false)]);
        assert!(p.is_finger(), "still a finger in the frame it is lifted");
        p.read(&[touch(TouchPhase::Start, Some(0.2)), button(0.0, true)]);
        assert!(!p.is_finger() && p.pen_seen);
        assert_eq!(p.press_force, Some(0.2));
        p.read(&[
            touch(TouchPhase::Move, Some(0.8)),
            Event::PointerMoved(Pos2::new(4.0, 0.0)),
        ]);
        assert_eq!(p.moves, [(Pos2::new(4.0, 0.0), Some(0.8))]);
        p.read(&[touch(TouchPhase::End, None), button(4.0, false)]);
        // The mouse afterwards has no pressure and is no finger.
        p.read(&[Event::PointerMoved(Pos2::new(5.0, 0.0)), button(5.0, true)]);
        assert!(!p.is_finger() && p.press_force.is_none());
    }

    #[test]
    fn taps_are_short_and_still() {
        let mut g = TouchGesture::new(1.0);
        g.follow(2, Vec2::new(3.0, 1.0), 1.01);
        assert!(g.may_be_tap(1.2) && !g.may_be_tap(1.5));
        g.follow(3, Vec2::new(2.0, 0.0), 1.0);
        assert_eq!(g.fingers(), 3);
        g.follow(2, Vec2::new(20.0, 0.0), 1.0);
        assert!(!g.may_be_tap(1.2));
        // Moving back does not make it a tap again.
        g.follow(2, Vec2::new(-20.0, 0.0), 1.0);
        assert!(!g.may_be_tap(1.2));
        let mut pinch = TouchGesture::new(0.0);
        pinch.follow(2, Vec2::ZERO, 1.3);
        assert!(!pinch.may_be_tap(0.1));
    }
}
