//! Integration tests for the `pool` module.

use dp_core::pool::ObjectPool;

#[derive(Debug, PartialEq)]
struct Bullet {
    id: u32,
}

#[test]
fn pool_reuses_released_items() {
    let mut next_id = 0;
    let mut pool = ObjectPool::new(|| {
        next_id += 1;
        Bullet { id: next_id }
    });

    let first = pool.acquire();
    assert_eq!(first.id, 1);
    pool.release(first);

    let second = pool.acquire();
    assert_eq!(second.id, 1);
    assert_eq!(pool.created(), 1);
}

#[test]
fn pool_manufactures_items_when_empty() {
    let mut next_id = 0;
    let mut pool = ObjectPool::new(move || {
        next_id += 1;
        next_id
    });

    assert_eq!(pool.acquire(), 1);
    assert_eq!(pool.acquire(), 2);
    assert_eq!(pool.available(), 0);
    assert_eq!(pool.created(), 2);
}

#[test]
fn with_capacity_prefills_free_slots() {
    let mut next_id = 0;
    let mut pool = ObjectPool::with_capacity(
        || {
            next_id += 1;
            next_id
        },
        3,
    );

    assert_eq!(pool.available(), 3);
    assert_eq!(pool.created(), 3);

    let item = pool.acquire();
    assert_eq!(pool.available(), 2);
    pool.release(item);
    assert_eq!(pool.available(), 3);
}

#[test]
fn release_increases_available_count() {
    let mut pool = ObjectPool::new(|| String::from("particle"));
    let particle = pool.acquire();
    assert_eq!(pool.available(), 0);
    pool.release(particle);
    assert_eq!(pool.available(), 1);
    assert_eq!(pool.created(), 1);
}
