mod core;

fn main() {
    let mut app = core::App::new();
    app.init();
    app.loop_game();
}
