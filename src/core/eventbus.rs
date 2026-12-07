use std::{
    any::{Any, TypeId},
    collections::{HashMap, VecDeque},
};

pub trait Event: Any + 'static {
    fn as_any(&self) -> &dyn Any;
}

impl<T: Any + 'static> Event for T {
    fn as_any(&self) -> &dyn Any {
        self
    }
}

pub struct WindowResizeEvent {
    pub new_size: [u32; 2]
}

type Callback = Box<dyn Fn(&dyn Event) + 'static>;

pub struct EventBus {
    listeners: HashMap<TypeId, Vec<Callback>>,
    queue: VecDeque<Box<dyn Event>>,
}

impl EventBus {
    pub fn new() -> Self {
        Self {
            listeners: HashMap::new(),
            queue: VecDeque::new(),
        }
    }

    pub fn publish<T: Event>(&mut self, event: T) {
        self.queue.push_back(Box::new(event));
    }

    pub fn subscribe<T: Event, F>(&mut self, cb: F)
    where
        F: Fn(&T) + 'static,
    {
        let wrapper: Callback = Box::new(move |event: &dyn Event| {
            if let Some(concrete_event) = event.as_any().downcast_ref::<T>() {
                cb(concrete_event);
            }
        });

        self.listeners
            .entry(TypeId::of::<T>())
            .or_default()
            .push(wrapper);
    }

    pub fn process(&mut self) {
        while let Some(event) = self.queue.pop_front() {
            let type_id = (*event).type_id();

            if let Some(callbacks) = self.listeners.get(&type_id) {
                for callback in callbacks {
                    callback(&*event);
                }
            }
        }
    }
}
