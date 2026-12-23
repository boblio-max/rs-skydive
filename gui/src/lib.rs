use enigo::{
    Button, Coordinate,
    Direction::{Click, Press, Release},
    Enigo, Key, Keyboard, Mouse, Settings,
};

pub fn demo() {
    let mut enigo = Enigo::new(&Settings::default()).unwrap();
    // Move mouse to absolute coordinates (500, 200) and left-click
    enigo.move_mouse(500, 200, Coordinate::Abs).unwrap();
    enigo.button(Button::Left, Click).unwrap();

    // Move mouse relative to current position
    enigo.move_mouse(100, -50, Coordinate::Rel).unwrap();

    // Type a string
    enigo.text("Hello from Rust!").unwrap();

}