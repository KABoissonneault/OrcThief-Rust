use crate::orc_thief::model;
use sdl3::get_error;
use sdl3::render::WindowCanvas;
use sdl3::video::Window;
use std::time::Duration;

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

    pub fn canvas(&mut self) -> &mut WindowCanvas {
        &mut self.canvas
    }
}

// Task operating on the view each frame
pub trait ViewFrameTask {
    fn execute(&mut self, model: &model::Model, view: &mut View, frame_delay: Duration);
}

// Frame-based runner for the view and the tasks that want to operate on it
// The model runner has a variable frame delay, refreshing as often as desired by
// the game
pub struct ViewFrameRunner {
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
    pub fn update(&mut self, model: &model::Model, view: &mut View, time: Duration) {
        for task in &mut self.tasks {
            task.execute(model, view, time);
        }

        if !view.canvas.present() {
            let error = get_error();
            println!("[error] canvas present failed: {error}");
        }
    }
}
