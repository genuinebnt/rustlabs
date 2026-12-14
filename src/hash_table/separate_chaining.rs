use std::{
    borrow::Borrow,
    hash::{Hash, Hasher},
};

#[derive(Debug)]
pub struct HashSet<T> {
    buckets: Vec<Vec<T>>,
    len: usize,
}

impl<T> HashSet<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            buckets: (0..capacity.max(1)).map(|_| Vec::new()).collect(),
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn load_factor(&self) -> f64 {
        self.len() as f64 / self.capacity() as f64
    }

    pub fn capacity(&self) -> usize {
        self.buckets.len()
    }
}

impl<T> HashSet<T>
where
    T: Hash + Eq,
{
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let hash = self.hash(key);
        let bucket = &self.buckets[hash];
        bucket.iter().any(|v| v.borrow() == key)
    }

    pub fn insert(&mut self, key: T) -> bool {
        if self.contains(&key) {
            return false;
        }

        if (self.len + 1) as f64 / self.capacity() as f64 > 0.75 {
            self.resize();
        }

        let hash = self.hash(&key);
        self.buckets[hash].push(key);
        self.len += 1;
        true
    }

    pub fn delete<Q>(&mut self, key: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let hash = self.hash(key);
        let bucket = &mut self.buckets[hash];

        if let Some(index) = bucket.iter().position(|v| v.borrow() == key) {
            bucket.swap_remove(index);
            self.len -= 1;
            return true;
        }

        false
    }

    fn resize(&mut self) {
        let new_capacity = self.capacity() * 2;

        let old_buckets = std::mem::take(&mut self.buckets);
        let mut new_buckets: Vec<Vec<_>> = (0..new_capacity).map(|_| Vec::new()).collect();

        for bucket in old_buckets {
            for key in bucket {
                let hash = Self::hash_with_capacity(&key, new_capacity);
                new_buckets[hash].push(key);
            }
        }

        self.buckets = new_buckets;
    }

    fn hash<Q>(&self, key: &Q) -> usize
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        Self::hash_with_capacity(key, self.capacity())
    }

    fn hash_with_capacity<Q>(key: &Q, capacity: usize) -> usize
    where
        T: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        key.hash(&mut hasher);
        (hasher.finish() as usize) % capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_with_requested_capacity() {
        let set: HashSet<u64> = HashSet::new(5);
        assert_eq!(set.capacity(), 5);

        let set: HashSet<u64> = HashSet::new(0);
        assert_eq!(set.capacity(), 1);
    }

    #[test]
    fn new_set_is_empty() {
        let set: HashSet<u64> = HashSet::new(8);
        assert_eq!(set.len(), 0);
    }

    #[test]
    fn insert_into_empty_set() {
        let mut set = HashSet::new(5);
        set.insert(1);
        set.insert(2);
        set.insert(3);

        assert_eq!(set.len(), 3);
        assert_eq!(set.capacity(), 5);
        assert!(set.contains(&1));
        assert!(set.contains(&2));
        assert!(set.contains(&3));
        assert!(!set.contains(&4));
    }

    #[test]
    fn resize_when_load_factor_exceeds_threshold() {
        let mut set = HashSet::new(4);

        set.insert(1);
        set.insert(2);
        set.insert(3);

        assert_eq!(set.capacity(), 4);

        set.insert(4);

        assert_eq!(set.capacity(), 8);
        assert_eq!(set.len(), 4);
    }

    #[test]
    fn resizing_preserves_all_existing_keys() {
        let mut set = HashSet::new(4);

        for key in 0..20 {
            set.insert(key);
        }

        for key in 0..20 {
            assert!(set.contains(&key));
        }

        assert_eq!(set.len(), 20);
    }

    #[test]
    fn duplicate_does_not_trigger_resize() {
        let mut set = HashSet::new(4);

        set.insert(1);
        set.insert(2);
        set.insert(3);

        assert!(!set.insert(1));

        assert_eq!(set.capacity(), 4);
        assert_eq!(set.len(), 3);
    }

    #[test]
    fn deletion_updates_load_factor() {
        let mut set = HashSet::new(4);

        set.insert(1);
        set.insert(2);

        assert_eq!(set.load_factor(), 0.5);

        assert!(set.delete(&1));

        assert_eq!(set.load_factor(), 0.25);
    }

    #[test]
    fn resizing_does_not_allow_duplicate_keys() {
        let mut set = HashSet::new(4);

        set.insert(5);
        set.insert(1);
        set.insert(2);
        set.insert(3);

        assert!(!set.insert(5));
        assert_eq!(set.len(), 4);
    }

    #[test]
    fn support_borrow_lookup() {
        let mut set = HashSet::new(8);
        set.insert("rust".to_string());

        assert!(set.contains("rust"));
        assert!(!set.contains("rustecean"));
    }

    #[test]
    fn delete_using_borrowed_str() {
        let mut set = HashSet::new(8);
        set.insert(String::from("rust"));

        assert!(set.delete("rust"));
        assert!(!set.contains("rust"));
        assert_eq!(set.len(), 0);
    }

    #[test]
    fn delete_using_string_reference() {
        let mut set = HashSet::new(8);
        set.insert(String::from("rust"));

        assert!(set.delete(&String::from("rust")));
        assert_eq!(set.len(), 0);
    }

    #[test]
    fn collision_test() {
        #[derive(Debug, PartialEq, Eq)]
        struct CollisionKey(u64);

        impl Hash for CollisionKey {
            fn hash<H: Hasher>(&self, state: &mut H) {
                0.hash(state);
            }
        }

        let mut set = HashSet::new(10);

        for key in 0..10 {
            set.insert(CollisionKey(key));
        }

        assert_eq!(set.len(), 10);

        assert!((0..10).all(|key| { set.contains(&CollisionKey(key)) }));

        for key in 0..10 {
            assert!(!set.insert(CollisionKey(key)));
        }

        assert_eq!(set.len(), 10);

        for key in [2, 5, 8] {
            assert!(set.delete(&CollisionKey(key)));
        }

        assert_eq!(set.len(), 7);

        for key in 0..10 {
            let should_exist = ![2, 5, 8].contains(&key);

            assert_eq!(set.contains(&CollisionKey(key)), should_exist);
        }

        assert!(!set.delete(&CollisionKey(100)));

        set.resize();

        for key in 0..10 {
            let should_exist = ![2, 5, 8].contains(&key);

            assert_eq!(set.contains(&CollisionKey(key)), should_exist);
        }

        assert_eq!(set.len(), 7);
    }
}
