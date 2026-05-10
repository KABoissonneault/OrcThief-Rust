use std::time::Instant;

mod orc_thief;

pub fn main() {
    let sdl_context = sdl3::init().unwrap();

    println!("Hello, {}!", sdl3::get_platform());

    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("OrcThief", 800, 600)
        .position_centered()
        .build()
        .unwrap();

    let system = orc_thief::System::new(sdl_context, window);
    let mut game = orc_thief::Game::new(&system);
    game.add_model_frame_task(Box::new(orc_thief::ModelIncrement {}));
    game.add_view_frame_task(Box::new(orc_thief::CanvasGlow { speed: 25.0 }));

    let mut last_time = Instant::now();
    game.start();
    loop {
        let now = Instant::now();
        let delta = now - last_time;
        last_time = now;

        game.update(delta);
        if game.must_quit() {
            break;
        }
        std::thread::yield_now();
    }
}
