//! Object pool for frequently spawned simulation entities.

/// Reuses items instead of allocating them every frame.
///
/// The factory is called only when the free list is empty, which keeps bullet
/// and particle churn off the allocator during gameplay.
pub struct ObjectPool<T, F>
where
    F: FnMut() -> T,
{
    factory: F,
    free: Vec<T>,
    created: usize,
}

impl<T, F> ObjectPool<T, F>
where
    F: FnMut() -> T,
{
    /// Creates an empty pool.
    pub fn new(factory: F) -> Self {
        Self {
            factory,
            free: Vec::new(),
            created: 0,
        }
    }

    /// Creates a pool with `capacity` items already available.
    pub fn with_capacity(mut factory: F, capacity: usize) -> Self {
        let free = (0..capacity).map(|_| factory()).collect();
        Self {
            factory,
            free,
            created: capacity,
        }
    }

    /// Takes an item, manufacturing one when the free list is empty.
    pub fn acquire(&mut self) -> T {
        if let Some(item) = self.free.pop() {
            return item;
        }
        self.created += 1;
        (self.factory)()
    }

    /// Returns an item to the free list.
    pub fn release(&mut self, item: T) {
        self.free.push(item);
    }

    /// Items waiting to be reused.
    pub fn available(&self) -> usize {
        self.free.len()
    }

    /// Total items manufactured so far.
    pub fn created(&self) -> usize {
        self.created
    }
}
