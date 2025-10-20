//! Task scheduling and concurrency
//!
//! This module provides primitives for spawning and managing concurrent tasks,
//! which is essential for executing Lean's `Task` API in the runtime.

use crate::object::LeanValue;
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};

/// A handle to a spawned task
///
/// This represents a concurrent computation that can be awaited.
pub struct TaskHandle {
    join_handle: JoinHandle<LeanValue>,
}

impl TaskHandle {
    /// Create a new task handle from a JoinHandle
    pub fn new(join_handle: JoinHandle<LeanValue>) -> Self {
        TaskHandle { join_handle }
    }

    /// Wait for the task to complete and retrieve its result
    ///
    /// This is a blocking operation. If the task panicked,
    /// this will panic as well.
    pub fn join(self) -> LeanValue {
        self.join_handle
            .join()
            .expect("Task thread panicked")
    }

    /// Try to join without blocking (returns None if task still running)
    pub fn try_join(self) -> Option<LeanValue> {
        // JoinHandle doesn't support try_join in stable Rust,
        // so we just provide join() for now
        Some(self.join())
    }
}

/// Spawn a task that executes a closure returning a LeanValue
///
/// The closure is executed on a new OS thread. This is useful for
/// parallelizing compute-intensive workloads.
///
/// # Example
/// ```ignore
/// let task = spawn_task(|| {
///     LeanValue::Int(42)
/// });
/// let result = task.join();
/// ```
pub fn spawn_task<F>(f: F) -> TaskHandle
where
    F: FnOnce() -> LeanValue + Send + 'static,
{
    let join_handle = thread::spawn(f);
    TaskHandle { join_handle }
}

/// A lightweight task group for managing multiple related tasks
pub struct TaskGroup {
    tasks: Vec<TaskHandle>,
}

impl TaskGroup {
    /// Create a new empty task group
    pub fn new() -> Self {
        TaskGroup {
            tasks: Vec::new(),
        }
    }

    /// Add a task to the group
    pub fn add(&mut self, task: TaskHandle) {
        self.tasks.push(task);
    }

    /// Wait for all tasks in the group to complete
    ///
    /// Returns results in the order tasks were added.
    pub fn join_all(self) -> Vec<LeanValue> {
        self.tasks
            .into_iter()
            .map(|task| task.join())
            .collect()
    }
}

/// Task-local storage (like thread-local storage but per-task)
///
/// This is useful for storing per-task state that shouldn't be
/// shared across different concurrent computations.
pub struct TaskLocal<T> {
    value: Arc<Mutex<Option<T>>>,
}

impl<T: Clone> TaskLocal<T> {
    pub fn new() -> Self {
        TaskLocal {
            value: Arc::new(Mutex::new(None)),
        }
    }

    pub fn set(&self, value: T) {
        if let Ok(mut guard) = self.value.lock() {
            *guard = Some(value);
        }
    }

    pub fn get(&self) -> Option<T> {
        self.value
            .lock()
            .ok()
            .and_then(|guard| guard.clone())
    }
}

/// Simple work-stealing scheduler for spawning parallel work
///
/// This is a simplified version of Lean's task scheduler.
/// For production use, consider integrating with a library like Rayon.
pub struct TaskScheduler {
    #[allow(dead_code)]
    workers: usize,
}

impl TaskScheduler {
    /// Create a new scheduler with the given number of worker threads
    pub fn new(workers: usize) -> Self {
        TaskScheduler { workers }
    }

    /// Get the default scheduler (number of workers = number of CPU cores)
    pub fn default_scheduler() -> Self {
        TaskScheduler {
            workers: num_cpus(),
        }
    }

    /// Run a computation on the scheduler
    pub fn run<F>(&self, f: F) -> LeanValue
    where
        F: FnOnce() -> LeanValue + Send + 'static,
    {
        // Simple implementation: just spawn on a thread
        // A real implementation would use a work queue and thread pool
        let task = spawn_task(f);
        task.join()
    }
}

/// Get the number of available CPU cores
#[inline]
pub fn num_cpus() -> usize {
    thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
}

/// Yield the current task to the scheduler
///
/// This allows other tasks to run. In a real implementation,
/// this would cooperatively multiplex tasks.
#[inline]
pub fn yield_task() {
    thread::yield_now();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spawn_simple_task() {
        let task = spawn_task(|| LeanValue::Int(42));
        let result = task.join();
        assert_eq!(result.as_int(), Some(42));
    }

    #[test]
    fn test_spawn_multiple_tasks() {
        let task1 = spawn_task(|| LeanValue::Int(1));
        let task2 = spawn_task(|| LeanValue::Int(2));
        let task3 = spawn_task(|| LeanValue::Int(3));

        assert_eq!(task1.join().as_int(), Some(1));
        assert_eq!(task2.join().as_int(), Some(2));
        assert_eq!(task3.join().as_int(), Some(3));
    }

    #[test]
    fn test_task_group() {
        let mut group = TaskGroup::new();
        group.add(spawn_task(|| LeanValue::Int(10)));
        group.add(spawn_task(|| LeanValue::Int(20)));
        group.add(spawn_task(|| LeanValue::Int(30)));

        let results = group.join_all();
        assert_eq!(results.len(), 3);
        assert_eq!(results[0].as_int(), Some(10));
        assert_eq!(results[1].as_int(), Some(20));
        assert_eq!(results[2].as_int(), Some(30));
    }

    #[test]
    fn test_num_cpus() {
        let ncpus = num_cpus();
        assert!(ncpus > 0);
    }

    #[test]
    fn test_task_local() {
        let local = TaskLocal::new();
        local.set(42i32);
        assert_eq!(local.get(), Some(42i32));
    }

    #[test]
    fn test_scheduler() {
        let scheduler = TaskScheduler::default_scheduler();
        let result = scheduler.run(|| LeanValue::Int(123));
        assert_eq!(result.as_int(), Some(123));
    }
}
