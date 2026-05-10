use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::render::WindowCanvas;
use sdl3::video::Window;
use sdl3::{EventPump, Sdl, get_error};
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

// Structure containing the state of the game being simulated. Does not contain any rendering,
// just world data needed for the simulation
pub struct Model {
    counter: Duration,
}

impl Model {
    pub fn new() -> Model {
        Model {
            counter: Duration::new(0, 0),
        }
    }
}

// Task operating on the model each frame
pub trait ModelFrameTask {
    fn execute(&mut self, model: &mut Model, frame_delay: Duration);
}

// Frame-based runner for the model and the tasks that want to operate on it
// The model runner has a fixed frame delay, so all updates have the same delay,
// helping the model have deterministic simulations
pub struct ModelFrameRunner {
    frame_delay: Duration,
    frame_buffer: Duration,
    tasks: Vec<Box<dyn ModelFrameTask>>,
}

impl ModelFrameRunner {
    pub fn new(frame_delay: Duration) -> ModelFrameRunner {
        ModelFrameRunner {
            frame_delay,
            frame_buffer: Duration::new(0, 0),
            tasks: Vec::new(),
        }
    }

    // Add a task to run on update
    pub fn add_task(&mut self, task: Box<dyn ModelFrameTask>) {
        self.tasks.push(task);
    }

    // Starts the model for simulation. Future updates will be relative to this moment in time
    pub fn start(&mut self) {}

    // Runs all the tasks at fixed frame delay
    // Returns true if the model was updated
    pub fn update(&mut self, model: &mut Model, time: Duration) -> bool {
        self.frame_buffer += time;

        let mut any_update = false;
        while self.frame_buffer > self.frame_delay {
            self.frame_buffer -= self.frame_delay;

            if !self.tasks.is_empty() {
                any_update = true;
            }

            for task in &mut self.tasks {
                task.execute(model, self.frame_delay);
            }
        }

        any_update
    }
}

// Structure containing the data for the view on the game model. Should not
// contain anything that is critical for gameplay
pub struct View {
    canvas: WindowCanvas,
}

impl View {
    pub fn new(window: Window) -> View {
        View {
            canvas: window.into_canvas(),
        }
    }
}

// Task operating on the view each frame
pub trait ViewFrameTask {
    fn execute(&mut self, model: &Model, view: &mut View, frame_delay: Duration);
}

// Frame-based runner for the view and the tasks that want to operate on it
// The model runner has a variable frame delay, refreshing as often as desired by
// the game
struct ViewFrameRunner {
    tasks: Vec<Box<dyn ViewFrameTask>>,
}

impl ViewFrameRunner {
    pub fn new() -> ViewFrameRunner {
        ViewFrameRunner { tasks: Vec::new() }
    }

    // Add a task to be run on view updates
    pub fn add_task(&mut self, task: Box<dyn ViewFrameTask>) {
        self.tasks.push(task);
    }

    // Starts the view for rendering. Future updates will be relative to this moment in time
    pub fn start(&mut self) {}

    // Runs all the tasks at variable frame delay
    pub fn update(&mut self, model: &Model, view: &mut View, time: Duration) {
        for task in &mut self.tasks {
            task.execute(model, view, time);
        }

        if !view.canvas.present() {
            let error = get_error();
            println!("[error] canvas present failed: {error}");
        }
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
    model: Model,
    model_frame_runner: ModelFrameRunner,
    view: View,
    view_frame_runner: ViewFrameRunner,
    must_quit: bool,
}

impl Game {
    pub fn new(system: &System) -> Game {
        let view = View::new(system.window());
        let event_pump = system.sdl_context.event_pump().unwrap();
        Game {
            event_pump,
            model: Model::new(),
            model_frame_runner: ModelFrameRunner::new(Duration::from_millis(20)),
            view,
            view_frame_runner: ViewFrameRunner::new(),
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

    pub fn add_model_frame_task(&mut self, task: Box<dyn ModelFrameTask>) {
        self.model_frame_runner.add_task(task);
    }

    pub fn add_view_frame_task(&mut self, task: Box<dyn ViewFrameTask>) {
        self.view_frame_runner.add_task(task);
    }

    pub fn must_quit(&self) -> bool {
        self.must_quit
    }
}

pub struct ModelIncrement;

impl ModelFrameTask for ModelIncrement {
    fn execute(&mut self, model: &mut Model, frame_delay: Duration) {
        model.counter += frame_delay;
    }
}

pub struct CanvasGlow {
    pub speed: f64,
}

impl ViewFrameTask for CanvasGlow {
    fn execute(&mut self, model: &Model, view: &mut View, _: Duration) {
        let i: u8 = (((model.counter.as_secs_f64() * self.speed) as u64) % 256) as u8;
        if i < 128 {
            view.canvas
                .set_draw_color(Color::RGB(2 * i, 64, 255 - 2 * i));
        } else {
            let j = 255 - i;
            view.canvas
                .set_draw_color(Color::RGB(2 * j, 0, 255 - 2 * j));
        }

        view.canvas.clear();
    }
}
