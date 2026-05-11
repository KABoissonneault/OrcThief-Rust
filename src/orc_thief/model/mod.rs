use std::time::Duration;

// Structure containing the state of the game being simulated. Does not contain any rendering,
// just world data needed for the simulation
pub struct Model {
    pub counter: Duration,
}

impl Model {}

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
