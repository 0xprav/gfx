use sdl2::{keyboard::Keycode, pixels::Color, rect::Rect, render::Canvas, video::Window};
const SCREEN_HEIGHT: usize = 480;
const SCREEN_WIDTH: usize = 600;
pub struct Player {
    red_bus: [u8; SCREEN_WIDTH * SCREEN_HEIGHT],
    green_bus: [u8; SCREEN_WIDTH * SCREEN_HEIGHT],
    blue_bus: [u8; SCREEN_WIDTH * SCREEN_HEIGHT],
    //    canvas: win
}
//   let mut canvas = window.into_canvas().present_vsync().build().unwrap();
impl Player {
    pub fn new() -> Self {
        Player {
            red_bus: [0; SCREEN_WIDTH * SCREEN_HEIGHT],
            green_bus: [0; SCREEN_WIDTH * SCREEN_HEIGHT],
            blue_bus: [0; SCREEN_WIDTH * SCREEN_HEIGHT],
        }
    }
    pub fn _draw_screen() {
        //canvas.set_draw_color(Color::RGB(0, 0, 0));
        //canvas.clear();
    }
}
