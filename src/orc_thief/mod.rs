pub mod model;
pub mod view;

use sdl3::keyboard::Keycode;
use sdl3::video::Window;
use sdl3::{EventPump, Sdl};
use std::time::Duration;

// Essential per-program resources
pub struct System {
    sdl_context: Sdl,
    window: Window,
}

impl System {
    pub fn new(sdl_context: Sdl, window: Window) -> System {
        System {
            sdl_context,
            window,
        }
    }

    // Main window of the program
    pub fn window(&self) -> Window {
        self.window.clone()
    }
}

// Structure containing the components used by the game
// The three main components are Event, Model, and View
// On each game update, each component is updated in their respective order
// Events are updated as frequently as possible
// Model is updated after a fixed delay as passed, so all its frames have the same delay
// View is updated if the model had any change
pub struct Game {
    event_pump: EventPump,
    model: model::Model,
    model_frame_runner: model::ModelFrameRunner,
    view: view::View,
    view_frame_runner: view::ViewFrameRunner,
    must_quit: bool,
}

impl Game {
    pub fn new(system: &System) -> Game {
        let view = view::View::new(system.window());
        let event_pump = system.sdl_context.event_pump().unwrap();
        Game {
            event_pump,
            model: model::Model {
                counter: Duration::new(0, 0),
            },
            model_frame_runner: model::ModelFrameRunner::new(Duration::from_millis(20)),
            view,
            view_frame_runner: view::ViewFrameRunner::new(),
            must_quit: false,
        }
    }

    // Starts the game simulation
    pub fn start(&mut self) {
        self.model_frame_runner.start();
        self.view_frame_runner.start();
    }

    // Updates the game simulation for the specified amount of time
    pub fn update(&mut self, time: Duration) {
        for event in self.event_pump.poll_iter() {
            match event {
                sdl3::event::Event::Quit { .. }
                | sdl3::event::Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    self.must_quit = true;
                    return;
                }
                _ => {}
            }
        }

        self.model_frame_runner.update(&mut self.model, time);
        self.view_frame_runner
            .update(&self.model, &mut self.view, time);
    }

    pub fn add_model_frame_task(&mut self, task: Box<dyn model::ModelFrameTask>) {
        self.model_frame_runner.add_task(task);
    }

    pub fn add_view_frame_task(&mut self, task: Box<dyn view::ViewFrameTask>) {
        self.view_frame_runner.add_task(task);
    }

    pub fn must_quit(&self) -> bool {
        self.must_quit
    }
}
