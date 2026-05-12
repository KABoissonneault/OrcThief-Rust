use std::time::Duration;

use bevy_ecs::world::World;

// Structure containing the state of the game being simulated. Does not contain any rendering,
// just world data needed for the simulation
pub struct Model {
    world: World,
}

impl Model {
    pub fn new() -> Model {
        Model {
            world: World::default(),
        }
    }

    pub fn world(&self) -> &World {
        &self.world
    }
    pub fn world_mut(&mut self) -> &mut World {
        &mut self.world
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
        while self.frame_buffer >= self.frame_delay {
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

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::resource::Resource;

    #[derive(Resource, Default)]
    struct CallCount {
        count: i64,
    }

    struct CallCountTask;
    impl ModelFrameTask for CallCountTask {
        fn execute(&mut self, model: &mut Model, _: Duration) {
            model
                .world_mut()
                .get_resource_mut::<CallCount>()
                .unwrap()
                .count += 1;
        }
    }

    #[test]
    fn model_has_resource() {
        let mut model = Model::new();
        model.world_mut().insert_resource(CallCount::default());
        assert!(model.world().get_resource::<CallCount>().is_some());
    }

    #[test]
    fn task_called() {
        let mut model = Model::new();
        model.world_mut().insert_resource(CallCount::default());

        let mut runner = ModelFrameRunner::new(Duration::from_millis(20));
        runner.add_task(Box::new(CallCountTask {}));

        runner.start();
        runner.update(&mut model, Duration::from_millis(20));

        assert_eq!(model.world().get_resource::<CallCount>().unwrap().count, 1);

        runner.update(&mut model, Duration::from_millis(100));

        assert_eq!(model.world().get_resource::<CallCount>().unwrap().count, 6);
    }
}
