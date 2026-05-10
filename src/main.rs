use sdl3::keyboard::Keycode;
use sdl3::pixels::Color;
use sdl3::render::WindowCanvas;
use sdl3::video::Window;
use sdl3::{EventPump, Sdl};
use std::time::Instant;

// Essential per-program resources
pub struct System {
    sdl_context: Sdl,
    window: Window,
}

impl System {
    fn new(sdl_context: Sdl, window: Window) -> System {
        System {
            sdl_context,
            window,
        }
    }

    // Main window of the program
    fn window(&self) -> Window {
        self.window.clone()
    }
}

// Structure containing the state of the game being simulated. Does not contain any rendering,
// just world data needed for the simulation
pub struct Model {
    counter: f64,
}

impl Model {
    pub fn new() -> Model {
        Model { counter: 0.0 }
    }
}

// Task operating on the model each frame
pub trait ModelFrameTask {
    fn execute(&mut self, model: &mut Model, frame_delay: f64);
}

// Frame-based runner for the model and the tasks that want to operate on it
// The model runner has a fixed frame delay, so all updates have the same delay,
// helping the model have deterministic simulations
pub struct ModelFrameRunner {
    frame_delay: f64,
    frame_buffer: f64,
    last_time: Instant,
    tasks: Vec<Box<dyn ModelFrameTask>>,
}

impl ModelFrameRunner {
    pub fn new(delay: f64) -> ModelFrameRunner {
        ModelFrameRunner {
            frame_delay: delay,
            frame_buffer: 0.0,
            last_time: Instant::now(),
            tasks: Vec::new(),
        }
    }

    // Add a task to run on update
    pub fn add_task(&mut self, task: Box<dyn ModelFrameTask>) {
        self.tasks.push(task);
    }

    // Starts the model for simulation. Future updates will be relative to this moment in time
    pub fn start(&mut self) {
        self.last_time = Instant::now();
    }

    // Runs all the tasks at fixed frame delay
    // Returns true if the model was updated
    pub fn update(&mut self, model: &mut Model) -> bool {
        let now = Instant::now();
        self.frame_buffer += now.duration_since(self.last_time).as_secs_f64();
        self.last_time = now;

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
    fn execute(&mut self, model: &Model, view: &mut View, frame_delay: f64);
}

// Frame-based runner for the view and the tasks that want to operate on it
// The model runner has a variable frame delay, refreshing as often as desired by
// the game
struct ViewFrameRunner {
    last_time: Instant,
    tasks: Vec<Box<dyn ViewFrameTask>>,
}

impl ViewFrameRunner {
    pub fn new() -> ViewFrameRunner {
        ViewFrameRunner {
            last_time: Instant::now(),
            tasks: Vec::new(),
        }
    }

    // Add a task to be run on view updates
    pub fn add_task(&mut self, task: Box<dyn ViewFrameTask>) {
        self.tasks.push(task);
    }

    // Starts the view for rendering. Future updates will be relative to this moment in time
    pub fn start(&mut self) {
        self.last_time = Instant::now();
    }

    // Runs all the tasks at variable frame delay
    pub fn update(&mut self, model: &Model, view: &mut View) {
        let now = Instant::now();
        let frame_delay = now.duration_since(self.last_time).as_secs_f64();
        self.last_time = now;

        for task in &mut self.tasks {
            task.execute(model, view, frame_delay);
        }

        view.canvas.present();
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
    fn new(system: &System) -> Game {
        let view = View::new(system.window());
        let event_pump = system.sdl_context.event_pump().unwrap();
        Game {
            event_pump,
            model: Model::new(),
            model_frame_runner: ModelFrameRunner::new(0.016),
            view,
            view_frame_runner: ViewFrameRunner::new(),
            must_quit: false,
        }
    }

    pub fn start(&mut self) {
        self.model_frame_runner.start();
        self.view_frame_runner.start();
    }

    pub fn update(&mut self) {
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

        let any_update = self.model_frame_runner.update(&mut self.model);
        if any_update {
            self.view_frame_runner.update(&self.model, &mut self.view);
        }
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

struct ModelIncrement;

impl ModelFrameTask for ModelIncrement {
    fn execute(&mut self, model: &mut Model, frame_delay: f64) {
        model.counter += frame_delay;
    }
}

struct CanvasGlow {
    speed: f64,
}

impl ViewFrameTask for CanvasGlow {
    fn execute(&mut self, model: &Model, view: &mut View, _: f64) {
        let i: u8 = (((model.counter * self.speed) as u64) % 256) as u8;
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

pub fn main() {
    let sdl_context = sdl3::init().unwrap();

    println!("Hello, {}!", sdl3::get_platform());

    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("OrcThief", 800, 600)
        .position_centered()
        .build()
        .unwrap();

    let system = System::new(sdl_context, window);
    let mut game = Game::new(&system);
    game.add_model_frame_task(Box::new(ModelIncrement {}));
    game.add_view_frame_task(Box::new(CanvasGlow { speed: 25.0 }));

    game.start();
    loop {
        game.update();
        if game.must_quit() {
            break;
        }
        std::thread::yield_now();
    }
}
