use slp_parser::Frame;

const STICK_SCALE: f32 = 80.0;
const TRIGGER_SCALE: f32 = 140.0;

pub fn recorded(frame: &Frame) -> [u8; 6] {
    let axis = |value: f32| (value * STICK_SCALE).round() as i8 as u8;
    [
        tm_replay::translate_buttons_from_slp(frame.buttons_mask),
        axis(frame.left_stick_coords.x),
        axis(frame.left_stick_coords.y),
        axis(frame.right_stick_coords.x),
        axis(frame.right_stick_coords.y),
        (frame.analog_trigger_value * TRIGGER_SCALE).round() as u8,
    ]
}
