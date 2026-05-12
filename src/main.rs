use bevy_ecs::resource::Resource;
use sdl3::pixels::Color;
use std::time::{Duration, Instant};

mod orc_thief;

#[derive(Default, Resource)]
struct ModelCounter {
    counter: Duration,
}

struct ModelIncrement;

impl orc_thief::model::ModelFrameTask for ModelIncrement {
    fn execute(&mut self, model: &mut orc_thief::model::Model, frame_delay: Duration) {
        model
            .world_mut()
            .get_resource_or_init::<ModelCounter>()
            .counter += frame_delay;
    }
}

pub struct CanvasGlow {
    pub speed: f64,
}

impl orc_thief::view::ViewFrameTask for CanvasGlow {
    fn execute(
        &mut self,
        model: &orc_thief::model::Model,
        view: &mut orc_thief::view::View,
        _: Duration,
    ) {
        match model.world().get_resource::<ModelCounter>() {
            Some(model_counter) => {
                let i: u8 =
                    (((model_counter.counter.as_secs_f64() * self.speed) as u64) % 256) as u8;
                if i < 128 {
                    view.canvas()
                        .set_draw_color(Color::RGB(2 * i, 64, 255 - 2 * i));
                } else {
                    let j = 255 - i;
                    view.canvas()
                        .set_draw_color(Color::RGB(2 * j, 0, 255 - 2 * j));
                }

                view.canvas().clear();
            }
            None => {}
        }
    }
}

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
    game.add_model_frame_task(Box::new(ModelIncrement {}));
    game.add_view_frame_task(Box::new(CanvasGlow { speed: 25.0 }));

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
